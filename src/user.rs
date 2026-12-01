use std::fs;

pub fn get_username() -> Option<String> {
    let proc_status_path = String::from("/proc/self/status");

    let proc_status_content = fs::read_to_string(&proc_status_path).ok()?;

    let user_uid: u32 = proc_status_content
        .lines()
        .find(|line| line.starts_with("Uid:"))?
        .split_whitespace()
        .nth(2)?
        .parse()
        .ok()?;

    let user_name_path = String::from("/etc/passwd");

    let user_name_content = fs::read_to_string(&user_name_path).expect("Reading a file failed.");

    Some(
        user_name_content
            .lines()
            .find(|line| line.split(':').nth(2) == Some(&user_uid.to_string()))?
            .split(':')
            .next()?
            .to_string(),
    )
}
