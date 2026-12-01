use std::fs;

pub fn get_available_memory() -> Option<f32> {
    let mem_info_path = String::from("/proc/meminfo");

    let mem_info_content = fs::read_to_string(&mem_info_path).ok()?;

    let mem_available: u32 = mem_info_content
        .lines()
        .find(|line| line.starts_with("MemAvailable:"))?
        .strip_prefix("MemAvailable:")?
        .strip_suffix("kB")?
        .trim()
        .parse()
        .ok()?;

    Some(mem_available as f32 / (1024.0 * 1024.0))
}

pub fn get_total_memory() -> Option<f32> {
    let mem_info_path = String::from("/proc/meminfo");

    let mem_info_content = fs::read_to_string(&mem_info_path).ok()?;

    let mem_total: u32 = mem_info_content
        .lines()
        .find(|line| line.starts_with("MemTotal:"))?
        .strip_prefix("MemTotal:")?
        .strip_suffix("kB")?
        .trim()
        .parse()
        .ok()?;

    Some(mem_total as f32 / (1024.0 * 1024.0))
}
