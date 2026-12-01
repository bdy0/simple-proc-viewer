use std::fs;
use std::thread;
use std::time::Duration;

fn get_cpu_times() -> Option<(u32, u32)> {
    let proc_stat_path = String::from("/proc/stat");

    let proc_stat_contents = fs::read_to_string(&proc_stat_path).ok()?;

    let mut total: u32 = 0;
    let mut idle: u32 = 0;

    let cur_line = proc_stat_contents
        .lines()
        .find(|line| line.starts_with("cpu"))?;

    let cur_line = cur_line.strip_prefix("cpu")?;

    for i in 0..7 {
        let added_value: u32 = cur_line.split_whitespace().nth(i)?.parse().ok()?;

        total += added_value;

        if i == 3 || i == 4 {
            idle += added_value;
        }
    }

    Some((total, idle))
}

pub fn get_cpu_usage() -> Option<f32> {
    let (total1, idle1) = get_cpu_times()?;

    thread::sleep(Duration::from_millis(100));

    let (total2, idle2) = get_cpu_times()?;

    let total_delta = total2 - total1;
    let idle_delta = idle2 - idle1;

    Some(((total_delta - idle_delta) as f32 / total_delta as f32) * 100.0)
}
