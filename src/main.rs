use std::process::Command;
use std::env;
use std::thread;
use std::time::Duration;
use colored::*;

fn send_notification(title: &str, msg: &str) {
    // جلب المعرف الحقيقي للمستخدم (UID) ديناميكياً لضمان عمل الإشعارات
    let sudo_uid = env::var("SUDO_UID").unwrap_or_else(|_| "1000".to_string());
    let user = env::var("SUDO_USER").unwrap_or_else(|_| "user".to_string());
    let dbus_path = format!("unix:path=/run/user/{}/bus", sudo_uid);

    let _ = Command::new("sudo")
        .args(&[
            "-u", &user, 
            "DISPLAY=:0", 
            &format!("DBUS_SESSION_BUS_ADDRESS={}", dbus_path),
            "notify-send", title, msg, "-i", "system-software-update"
        ])
        .status();
}

fn execute_step(name: &str, cmd: &str, success_msg: &str) -> bool {
    println!("⏳ جاري {}...", name.yellow().bold());
    let status = Command::new("sh").arg("-c").arg(cmd).status();
    
    match status {
        Ok(s) if s.success() => {
            println!("✅ {}", success_msg.green());
            true
        }
        _ => {
            println!("⚠️ {} {}", "فشل في".red(), name);
            false
        }
    }
}

fn main() {
    // التحقق من الصلاحيات بطريقة أكثر أماناً
    if !env::var("USER").map(|u| u == "root").unwrap_or(false) {
        println!("{}", "❌ خطأ سيادي: يجب تشغيل الوحش بصلاحيات sudo".red().bold());
        return;
    }

    println!("{}", "--------------------------------------------------".cyan());
    println!("{}", "🔥 Bakir-Opt v1.0 | النسخة الاحترافية العالمية".bold().bright_red());
    println!("{}", "--------------------------------------------------".cyan());

    send_notification("🔥 Bakir-Opt", "بدأت عملية الترميم الجراحي...");

    let steps = vec![
        ("الترميم الذاتي", "apt-get install -f -y", "تم إصلاح الحزم المكسورة"),
        ("تطهير الكاش", "sync; echo 3 > /proc/sys/vm/drop_caches", "تم تصفير ذاكرة النظام"),
        ("التنظيف العميق", "apt-get autoremove -y && apt-get clean", "تم حذف مخلفات النظام"),
        ("تحسين القرص", "fstrim -av", "تم تحسين أداء SSD"),
    ];

    for step in steps {
        execute_step(step.0, step.1, step.2);
        thread::sleep(Duration::from_millis(500));
    }

    println!("{}", "🚀 النظام الآن في قمة عطائه!".bright_cyan());
    send_notification("✅ اكتمل الترميم", "النظام الآن في حالة مثالية!");
}