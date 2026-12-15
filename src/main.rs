#![forbid(unsafe_code)]
//! SigmaOS-alerting — alerting manager CLI.
//!
//! Commands:
//!   alert add <title> <severity>        — create an alert
//!   alert list [--status S] [--sev S]   — list alerts
//!   alert resolve <id>                  — resolve an alert
//!   alert silence <id> <seconds>        — silence an alert
//!   alert unsilence <id>                — un-silence an alert
//!   alert delete <id>                   — delete an alert
//!   rule add <name> <type>              — create a rule
//!   rule list                           — list rules
//!   rule enable|disable <id>            — toggle a rule
//!   channel add <name> <type>           — create a channel
//!   channel list                        — list channels
//!   incident add <title> <severity>     — create an incident
//!   incident list                       — list incidents
//!   incident resolve <id>               — resolve an incident
//!   stats                               — manager statistics
//!
//! Severities: critical|high|medium|low|info (incidents lack info).
//! Rule types: threshold|change|absence|anomaly|composite.
//! Channel types: email|slack|webhook|pagerduty|sms.
//!
//! State: `--file PATH`, `$SIGMAOS_ALERTING_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/alerting.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_alerting::alert::AlertSeverity;
use sigmaos_alerting::channel::ChannelType;
use sigmaos_alerting::incident::IncidentSeverity;
use sigmaos_alerting::manager::AlertManager;
use sigmaos_alerting::rule::RuleType;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-alerting: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-alerting [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 alert add <title> <severity>\n\
         \x20 alert list [--status S] [--sev S]\n\
         \x20 alert resolve|silence|unsilence|delete <id> [seconds]\n\
         \x20 rule add <name> <type>\n\
         \x20 rule list\n\
         \x20 rule enable|disable <id>\n\
         \x20 channel add <name> <type>\n\
         \x20 channel list\n\
         \x20 incident add <title> <severity>\n\
         \x20 incident list\n\
         \x20 incident resolve <id>\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_ALERTING_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/alerting.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/alerting.json"))
        })
        .unwrap_or_else(|| PathBuf::from("alerting.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn alert_sev(s: &str) -> Option<AlertSeverity> {
    match s.to_ascii_lowercase().as_str() {
        "critical" => Some(AlertSeverity::Critical),
        "high" => Some(AlertSeverity::High),
        "medium" => Some(AlertSeverity::Medium),
        "low" => Some(AlertSeverity::Low),
        "info" => Some(AlertSeverity::Info),
        _ => None,
    }
}

fn incident_sev(s: &str) -> Option<IncidentSeverity> {
    match s.to_ascii_lowercase().as_str() {
        "critical" => Some(IncidentSeverity::Critical),
        "high" => Some(IncidentSeverity::High),
        "medium" => Some(IncidentSeverity::Medium),
        "low" => Some(IncidentSeverity::Low),
        _ => None,
    }
}

fn rule_type(s: &str) -> Option<RuleType> {
    match s.to_ascii_lowercase().as_str() {
        "threshold" => Some(RuleType::Threshold),
        "change" => Some(RuleType::Change),
        "absence" => Some(RuleType::Absence),
        "anomaly" => Some(RuleType::Anomaly),
        "composite" => Some(RuleType::Composite),
        _ => None,
    }
}

fn channel_type(s: &str) -> Option<ChannelType> {
    match s.to_ascii_lowercase().as_str() {
        "email" => Some(ChannelType::Email),
        "slack" => Some(ChannelType::Slack),
        "webhook" => Some(ChannelType::Webhook),
        "pagerduty" => Some(ChannelType::PagerDuty),
        "sms" => Some(ChannelType::SMS),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((group, sub)) = rest.split_first() else {
        usage();
    };
    let mut mgr = match AlertManager::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    mgr.initialize();
    let mut dirty = false;

    let code = match (group.as_str(), sub.first().map(String::as_str)) {
        ("alert", Some("add")) => {
            let (Some(title), Some(sev_s)) = (sub.get(1), sub.get(2)) else {
                return fail("usage: alert add <title> <severity>");
            };
            let Some(sev) = alert_sev(sev_s) else {
                return fail(format!("unknown severity: {sev_s}"));
            };
            let id = mgr.create_alert(title.clone(), sev);
            dirty = true;
            println!("{id}: {title}");
            ExitCode::SUCCESS
        }
        ("alert", Some("list")) => {
            let mut status_filter = None;
            let mut sev_filter = None;
            let mut i = 1;
            while i < sub.len() {
                match sub[i].as_str() {
                    "--status" => {
                        status_filter = sub.get(i + 1).cloned();
                        i += 1;
                    }
                    "--sev" => {
                        sev_filter = sub.get(i + 1).and_then(|s| alert_sev(s));
                        i += 1;
                    }
                    _ => {}
                }
                i += 1;
            }
            let alerts: Vec<_> = mgr
                .list_alerts()
                .into_iter()
                .filter(|a| {
                    status_filter
                        .as_deref()
                        .is_none_or(|s| format!("{:?}", a.status).eq_ignore_ascii_case(s))
                        && sev_filter.as_ref().is_none_or(|s| a.severity == *s)
                })
                .collect();
            for a in alerts {
                println!("{}\t{:?}\t{:?}\t{}", a.id, a.severity, a.status, a.title);
            }
            ExitCode::SUCCESS
        }
        ("alert", Some("resolve")) => {
            let Some(id) = sub.get(1) else {
                return fail("alert resolve requires an id");
            };
            if mgr.resolve_alert(id) {
                dirty = true;
                println!("{id}: resolved");
                ExitCode::SUCCESS
            } else {
                fail(format!("no such alert: {id}"))
            }
        }
        ("alert", Some("silence")) => {
            let (Some(id), Some(secs)) = (sub.get(1), sub.get(2)) else {
                return fail("usage: alert silence <id> <seconds>");
            };
            let secs: u64 = match secs.parse() {
                Ok(s) => s,
                Err(_) => return fail(format!("invalid seconds: {secs}")),
            };
            if mgr.silence_alert(id, secs) {
                dirty = true;
                println!("{id}: silenced for {secs}s");
                ExitCode::SUCCESS
            } else {
                fail(format!("no such alert: {id}"))
            }
        }
        ("alert", Some("unsilence")) => {
            let Some(id) = sub.get(1) else {
                return fail("alert unsilence requires an id");
            };
            if mgr.unsilence_alert(id) {
                dirty = true;
                println!("{id}: unsilenced");
                ExitCode::SUCCESS
            } else {
                fail(format!("no such alert: {id}"))
            }
        }
        ("alert", Some("delete")) => {
            let Some(id) = sub.get(1) else {
                return fail("alert delete requires an id");
            };
            if mgr.delete_alert(id) {
                dirty = true;
                println!("{id}: deleted");
                ExitCode::SUCCESS
            } else {
                fail(format!("no such alert: {id}"))
            }
        }
        ("rule", Some("add")) => {
            let (Some(name), Some(ty_s)) = (sub.get(1), sub.get(2)) else {
                return fail("usage: rule add <name> <type>");
            };
            let Some(ty) = rule_type(ty_s) else {
                return fail(format!("unknown rule type: {ty_s}"));
            };
            let id = mgr.create_rule(name.clone(), ty);
            dirty = true;
            println!("{id}: {name}");
            ExitCode::SUCCESS
        }
        ("rule", Some("list")) => {
            for r in mgr.list_rules() {
                println!("{}\t{:?}\t{:?}\t{}", r.id, r.rule_type, r.status, r.name);
            }
            ExitCode::SUCCESS
        }
        ("rule", Some("enable")) | ("rule", Some("disable")) => {
            let enable = sub[0] == "enable";
            let Some(id) = sub.get(1) else {
                return fail(format!("rule {} requires an id", sub[0]));
            };
            let ok = if enable {
                mgr.enable_rule(id)
            } else {
                mgr.disable_rule(id)
            };
            if ok {
                dirty = true;
                println!("{id}: {}", if enable { "enabled" } else { "disabled" });
                ExitCode::SUCCESS
            } else {
                fail(format!("no such rule: {id}"))
            }
        }
        ("channel", Some("add")) => {
            let (Some(name), Some(ty_s)) = (sub.get(1), sub.get(2)) else {
                return fail("usage: channel add <name> <type>");
            };
            let Some(ty) = channel_type(ty_s) else {
                return fail(format!("unknown channel type: {ty_s}"));
            };
            let id = mgr.create_channel(name.clone(), ty);
            dirty = true;
            println!("{id}: {name}");
            ExitCode::SUCCESS
        }
        ("channel", Some("list")) => {
            for c in mgr.list_channels() {
                println!("{}\t{:?}\t{:?}\t{}", c.id, c.channel_type, c.status, c.name);
            }
            ExitCode::SUCCESS
        }
        ("incident", Some("add")) => {
            let (Some(title), Some(sev_s)) = (sub.get(1), sub.get(2)) else {
                return fail("usage: incident add <title> <severity>");
            };
            let Some(sev) = incident_sev(sev_s) else {
                return fail(format!("unknown severity: {sev_s}"));
            };
            let id = mgr.create_incident(title.clone(), sev);
            dirty = true;
            println!("{id}: {title}");
            ExitCode::SUCCESS
        }
        ("incident", Some("list")) => {
            for i in mgr.list_incidents() {
                println!("{}\t{:?}\t{:?}\t{}", i.id, i.severity, i.status, i.title);
            }
            ExitCode::SUCCESS
        }
        ("incident", Some("resolve")) => {
            let Some(id) = sub.get(1) else {
                return fail("incident resolve requires an id");
            };
            if mgr.resolve_incident(id) {
                dirty = true;
                println!("{id}: resolved");
                ExitCode::SUCCESS
            } else {
                fail(format!("no such incident: {id}"))
            }
        }
        ("stats", None) => {
            let s = mgr.get_statistics();
            println!(
                "alerts:    {} ({} firing, {} resolved)",
                s.total_alerts, s.firing_alerts, s.resolved_alerts
            );
            println!("rules:     {} ({} enabled)", s.total_rules, s.enabled_rules);
            println!(
                "channels:  {} ({} active)",
                s.total_channels, s.active_channels
            );
            println!(
                "incidents: {} ({} active)",
                s.total_incidents, s.active_incidents
            );
            println!("uptime:    {}s", s.uptime);
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
