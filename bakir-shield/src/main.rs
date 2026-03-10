use std::process::{Command, Stdio};
use std::env;
use std::thread;
use std::time::Duration;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use colored::*;

fn send_notification(title: &str, msg: &str, urgency: &str) {
    let _ = Command::new("notify-send")
        .args(&[title, msg, "-i", "security-high", "-u", urgency, "-t", "4000"])
        .status();
}

fn monitor_logic() {
    let log_path = "/var/log/auth.log";
    if let Ok(file) = File::open(log_path) {
        let mut reader = BufReader::new(file);
        let _ = reader.seek(SeekFrom::End(0));
        loop {
            let mut line = String::new();
            if let Ok(len) = reader.read_line(&mut line) {
                if len > 0 && line.contains("Failed password") {
                    // نظام Anti-Brute Force: استخراج الـ IP وحظره
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if let Some(from_index) = parts.iter().position(|&r| r == "from") {
                        if let Some(ip) = parts.get(from_index + 1) {
                            let _ = Command::new("sudo").args(&["ufw", "deny", "from", ip]).status();
                            send_notification("🚨 حظر تلقائي", &format!("تم حظر المعتدي: {}", ip), "critical");
                        }
                    }
                }
            }
            thread::sleep(Duration::from_millis(500));
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 { display_help(); return; }

    match args[1].as_str() {
        "-all" => {
            let on = args.len() > 2 && args[2] == "on";
            let action = if on { "enable" } else { "disable" };
            let policy = if on { "deny" } else { "allow" };
            let _ = Command::new("sudo").args(&["ufw", "default", policy, "incoming"]).status();
            let _ = Command::new("sudo").args(&["ufw", "--force", action]).status();
            let msg = if on { "الحماية القصوى نشطة 🛡️" } else { "تم تعطيل الحماية ⚠️" };
            println!("{}", msg.yellow().bold());
        },
        "-ghost" => {
            if args.len() > 2 {
                let val = if args[2] == "on" { "1" } else { "0" };
                let _ = Command::new("sudo").args(&["sysctl", "-w", &format!("net.ipv4.icmp_echo_ignore_all={}", val)]).status();
                println!("{} وضع التخفي: {}", "👻".cyan(), args[2]);
            }
        },
        "-guard" => {
            println!("{}", "📡 إطلاق الحارس الصامت في الخلفية...".green().bold());
            let exe = env::current_exe().unwrap();
            let _ = Command::new("sudo").arg(exe).arg("--internal-monitor")
                .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
                .spawn().expect("فشل الإطلاق");
        },
        "-stop" => { // نظام الـ Kill-Switch
            let _ = Command::new("sudo").args(&["pkill", "-f", "--internal-monitor"]).status();
            println!("{}", "🛑 تم إيقاف جميع عمليات الحراسة بنجاح.".red().bold());
            send_notification("🛡️ Bakir-Shield", "تم إيقاف الحارس الصامت", "normal");
        },
        "-scan" => {
            println!("{}", "🔍 فحص المنافذ وتوليد تقرير...".cyan());
            let output = Command::new("sudo").args(&["ss", "-tulnp"]).output().expect("فشل الفحص");
            let mut file = File::create("network_report.txt").expect("فشل إنشاء التقرير");
            file.write_all(&output.stdout).expect("فشل كتابة التقرير");
            println!("{}", "✅ تم حفظ التقرير في: network_report.txt".green());
        },
        "--internal-monitor" => { monitor_logic(); },
        _ => display_help(),
    }
}

fn display_help() {
    println!("{}", "\n⚔️ Bakir-Shield v8.0 | نظام الحماية القتالية".bold().bright_cyan());
    println!(" • -all on/off  | التحكم الشامل");
    println!(" • -ghost on/off | التخفي عن الـ Ping");
    println!(" • -guard       | تفعيل الحارس (Anti-Brute Force)");
    println!(" • -stop        | إيقاف الحارس (Kill-Switch)");
    println!(" • -scan        | فحص وتوليد تقرير نصي\n");
}