// setup step descriptors. actual apply goes through pkexec helper.
#[derive(Debug, Clone)]
pub struct Step {
    pub id: &'static str,
    pub title: &'static str,
    pub check_cmd: &'static str,
    pub apply_cmd: &'static str,
    pub undo_cmd: &'static str,
}

pub fn steps() -> Vec<Step> {
    vec![
        Step { id: "zram", title: "zram (about 60 percent of ram)", check_cmd: "swapon --show | grep zram", apply_cmd: "modprobe zram && echo 60% >/sys/block/zram0/disksize", undo_cmd: "swapoff /dev/zram0 && rmmod zram" },
        Step { id: "earlyoom", title: "earlyoom", check_cmd: "systemctl is-active earlyoom", apply_cmd: "systemctl enable --now earlyoom", undo_cmd: "systemctl disable --now earlyoom" },
        Step { id: "idea_heap", title: "intellij heap cap", check_cmd: "grep -q Xmx ~/.config/JetBrains/idea.vmoptions 2>/dev/null", apply_cmd: "mkdir -p ~/.config/JetBrains && echo '-Xmx2g' >> ~/.config/JetBrains/idea.vmoptions", undo_cmd: "sed -i '/^-Xmx2g$/d' ~/.config/JetBrains/idea.vmoptions" },
        Step { id: "cpu_deleg", title: "cpu controller delegation", check_cmd: "grep -q Delegate=cpu /etc/systemd/system/user@.service.d/delegate.conf 2>/dev/null", apply_cmd: "mkdir -p /etc/systemd/system/user@.service.d && printf '[Service]\\nDelegate=cpu cpuset io memory pids\\n' > /etc/systemd/system/user@.service.d/delegate.conf", undo_cmd: "rm -f /etc/systemd/system/user@.service.d/delegate.conf" },
    ]
}
