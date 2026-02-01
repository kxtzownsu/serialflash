/* 
Globally used code, e.g:
- Packet structs
- Type Enums
- Logging
- etc
*/

#![allow(dead_code)]

use std::io::Write;
use std::path::Path;
use procfs::process::FDTarget;

// Logger
pub struct Logger;

static mut VERBOSE: bool = false;

impl Logger {
  pub fn init(verbose: bool) {
    unsafe {
      VERBOSE = verbose;
    }
  }

  pub fn verbose_enabled() -> bool {
    unsafe { VERBOSE }
  }
}

#[macro_export]
macro_rules! LOG {
  ($($arg:tt)*) => {
    println!(
      "INFO [{}:{}]: {}",
      file!(),
      line!(),
      format_args!($($arg)*)
    );
  };
}

#[macro_export]
macro_rules! LOG_VB {
  ($($arg:tt)*) => {
    if $crate::global::Logger::verbose_enabled() {
      println!(
        "VERBOSE [{}:{}]: {}",
        file!(),
        line!(),
        format_args!($($arg)*)
      );
    }
  };
}

#[macro_export]
macro_rules! LOG_FATAL {
  ($($arg:tt)*) => {{
    println!(
      "FATAL [{}:{}]: {}",
      file!(),
      line!(),
      format_args!($($arg)*)
    );
    std::process::exit(1)
  }};
}


// Utils
pub fn input(prompt: &str) -> String {
  print!("{}", prompt);
  std::io::stdout().flush().unwrap();

  let mut buffer = String::new();
  std::io::stdin()
    .read_line(&mut buffer)
    .expect("Failed to read line");

  buffer.trim().to_string()
}

pub fn confirm(prompt: &str) -> bool {
  let response = input(&format!("{} (y/N): ", prompt)).to_lowercase();
  matches!(response.as_str(), "y" | "yes")
}

pub fn is_file_used(file_path_to_check: &Path) -> Result<Vec<(i32, String)>, Box<dyn std::error::Error>> {
  let mut processes_using_file = Vec::new();
  for process in procfs::process::all_processes()? {
    let process = process?;
    if let Ok(fds) = process.fd() {
      for fd in fds {
        if let Ok(fd_info) = fd {
          if let FDTarget::Path(file_info) = fd_info.target {
            if file_info == file_path_to_check {
              processes_using_file.push((process.pid, process.cmdline()?.join(" ")));
              break;
            }
          }
        }
      }
    }
  }
  Ok(processes_using_file)
}