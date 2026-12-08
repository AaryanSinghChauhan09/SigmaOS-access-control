#![forbid(unsafe_code)]
//! sigmaos-access-control — ACL/policy manager CLI.
//!
//! Usage:
//!   sigmaos-access-control [--store f] policy add <id> <name> [type] |
//!                          policy list | policy get <id> | policy remove <id>
//!   sigmaos-access-control [--store f] grant <resource> <subject> <user|group|role|everyone> <perm> |
//!                          deny <resource> <subject> <stype> <perm> |
//!                          revoke <resource> <subject> <stype> <perm>
//!   sigmaos-access-control [--store f] check <resource> <subject> <stype> <perm>
//!   sigmaos-access-control [--store f] entries <resource> | stats
//!
//! Perms: read|write|execute|delete|admin (comma-separable).
//! Policy types: resource|role|attribute|mandatory|discretionary.
//! Store: --store > $SIGMAOS_ACL_STORE > XDG state sigmaos-access-control/acl.json.

use sigmaos_access_control::{
    AccessControlManager, AccessControlPolicy, AccessControlType, Permission, SubjectType,
};
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_ACL_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-access-control").join("acl.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-access-control: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-access-control [--store f] policy|grant|deny|revoke|check|entries|stats"
    );
    std::process::exit(2);
}

fn parse_perm(s: &str) -> Option<Permission> {
    Some(match s {
        "read" | "r" => Permission::Read,
        "write" | "w" => Permission::Write,
        "execute" | "x" => Permission::Execute,
        "delete" => Permission::Delete,
        "admin" => Permission::Admin,
        _ => return None,
    })
}

fn parse_stype(s: &str) -> Option<SubjectType> {
    Some(match s {
        "user" => SubjectType::User,
        "group" => SubjectType::Group,
        "role" => SubjectType::Role,
        "everyone" => SubjectType::Everyone,
        _ => return None,
    })
}

fn parse_atype(s: &str) -> Option<AccessControlType> {
    Some(match s {
        "resource" => AccessControlType::Resource,
        "role" => AccessControlType::Role,
        "attribute" => AccessControlType::Attribute,
        "mandatory" => AccessControlType::Mandatory,
        "discretionary" => AccessControlType::Discretionary,
        _ => return None,
    })
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };
    let rest = &args[1..];

    let mut m = AccessControlManager::new();
    if let Err(e) = m.load_from(&path) {
        return fail(format!("load {}: {e}", path.display()));
    }

    let mut dirty = true;
    let result: Result<(), String> = match cmd.as_str() {
        "policy" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(name)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let atype = match rest.get(3).map(String::as_str) {
                    Some(t) => match parse_atype(t) {
                        Some(a) => a,
                        None => return fail("bad policy type"),
                    },
                    None => AccessControlType::Discretionary,
                };
                let policy = AccessControlPolicy {
                    id: id.clone(),
                    name: name.clone(),
                    description: String::new(),
                    access_type: atype,
                    default_permissions: vec![Permission::Read],
                    entries: vec![],
                    enabled: true,
                };
                m.add_policy(policy);
                println!("{id}");
                Ok(())
            }
            Some("list") => {
                for p in m.get_all_policies() {
                    println!(
                        "{}\t{}\t{:?}\tenabled={}\tentries={}",
                        p.id,
                        p.name,
                        p.access_type,
                        p.enabled,
                        p.entries.len()
                    );
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(id) = rest.get(1) else { usage() };
                match m.get_policy(id) {
                    Some(p) => {
                        println!("id: {}", p.id);
                        println!("name: {}", p.name);
                        println!("type: {:?}", p.access_type);
                        println!("enabled: {}", p.enabled);
                        println!("default_perms: {:?}", p.default_permissions);
                        for e in &p.entries {
                            println!(
                                "  entry {} subject={} ({:?}) perms={:?} deny={}",
                                e.id, e.subject, e.subject_type, e.permissions, e.deny
                            );
                        }
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("policy '{id}' not found")),
                }
            }
            Some("remove") => {
                let Some(id) = rest.get(1) else { usage() };
                if m.remove_policy(id) {
                    Ok(())
                } else {
                    Err(format!("policy '{id}' not found"))
                }
            }
            _ => usage(),
        },
        "grant" | "deny" | "revoke" | "check" => {
            if rest.len() < 4 {
                usage();
            }
            let (resource, subject, stype_s, perm_s) = (&rest[0], &rest[1], &rest[2], &rest[3]);
            let Some(stype) = parse_stype(stype_s) else {
                return fail("subject type must be user|group|role|everyone");
            };
            let Some(perm) = parse_perm(perm_s) else {
                return fail("bad permission (read|write|execute|delete|admin)");
            };
            match cmd.as_str() {
                "grant" => {
                    if !m.grant_permission(resource, subject, stype, perm) {
                        return fail("grant failed");
                    }
                    println!("granted {perm_s} on {resource} to {subject}");
                    Ok(())
                }
                "deny" => {
                    if !m.deny_permission(resource, subject, stype, perm) {
                        return fail("deny failed");
                    }
                    println!("denied {perm_s} on {resource} to {subject}");
                    Ok(())
                }
                "revoke" => {
                    if !m.revoke_permission(resource, subject, &stype, &perm) {
                        return fail("revoke failed");
                    }
                    println!("revoked {perm_s} on {resource} from {subject}");
                    Ok(())
                }
                _ => {
                    let allowed = m.check_access(resource, subject, &stype, &perm);
                    println!("{}", if allowed { "allow" } else { "deny" });
                    dirty = false;
                    Ok(())
                }
            }
        }
        "entries" => {
            let Some(resource) = rest.get(1).or(rest.first()) else {
                usage()
            };
            for e in m.get_resource_entries(resource) {
                println!(
                    "{}\tsubject={}\t{:?}\tperms={:?}\tdeny={}",
                    e.id, e.subject, e.subject_type, e.permissions, e.deny
                );
            }
            dirty = false;
            Ok(())
        }
        "stats" => {
            let s = m.get_statistics();
            println!("policies: {}", s.total_policies);
            println!("entries: {}", s.total_entries);
            println!("resource_entries: {}", s.resource_entries);
            println!("enabled_policies: {}", s.enabled_policies);
            println!("user_entries: {}", s.user_entries);
            println!("group_entries: {}", s.group_entries);
            println!("role_entries: {}", s.role_entries);
            dirty = false;
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if dirty {
                if let Some(p) = path.parent() {
                    let _ = std::fs::create_dir_all(p);
                }
                if let Err(e) = m.save_to(&path) {
                    return fail(format!("save: {e}"));
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
