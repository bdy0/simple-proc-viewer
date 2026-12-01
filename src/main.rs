use cpu::get_cpu_usage;
use memory::get_available_memory;
use memory::get_total_memory;
use user::get_username;

mod user;

mod memory;

mod cpu;

fn main() {
    let user_name = get_username().unwrap_or(String::from("Anonymous"));
    println!("Hi {user_name}!");

    let mem_available = get_available_memory();
    let mem_total = get_total_memory();

    if mem_available.is_some() && mem_total.is_some() {
        let mem_used: f32 = mem_total.unwrap() - mem_available.unwrap();
        println!(
            "Memory Used: {mem_used:.2} GB / {:.2} GB",
            mem_total.unwrap()
        );
    } else {
        println!("Could not get memory usage!");
    }

    let cpu_usage = get_cpu_usage();

    if cpu_usage.is_some() {
        println!("CPU usage: {:.2}%", cpu_usage.unwrap());
    } else {
        println!("Could not get cpu usage!");
    }
}
