mod libargs;
mod global;

use libargs::ArgCheck;
use global::{Logger, confirm, is_file_used};

use std::path::Path;

use users::get_effective_uid;


fn main(){
  // init args
  let args = ArgCheck::new();
  let verbose = args.fbool("--verbose", "");
  let flags_disk = args.fequals_str("--disk", "-d");
  let flags_verification = args.fbool("--hash", "");
  let euid = get_effective_uid();

  Logger::init(verbose);

  if euid != 0 {
    LOG_FATAL!("You must run this as root!");
  }

  // "debug logs"
  // the user can send these in the event of a crash, it'll tell us
  // what stuff they enabled via CLI. of course it's only available via
  // verbose logging, as we don't want the console to get flooded with
  // useless things if you're a regular user
  LOG_VB!("-- serialflash config --");
  LOG!("Is verbose? {:?}", verbose);
  LOG_VB!("Disk? {}", !flags_disk.is_empty());
  LOG_VB!("Hash data? {}", flags_verification);

  if flags_verification {
    println!("Wait! Before you continue, you should know that if you're flashing a lot of data to your storage, that hashing could take a while to complete.");
    println!("Hashing will be done on both the client and the server for verification.");

    if !confirm("Do you want to continue?") {
      LOG_FATAL!("Exiting.");
    }
  }

  // TODO(kxtz): add disk selection menu


  // Now that we did that bootstrapping, we can finally do the actual serial stuff
  let serial_path = Path::new("/dev/ttyS0"); // AP UART is at ttyS0

  loop {
    match is_file_used(serial_path) {
      Ok(processes) if !processes.is_empty() => {
        LOG!("ttyS0 is in use, waiting...");
        std::thread::sleep(std::time::Duration::from_secs(1));
      },
      Ok(_) => {
        LOG_VB!("ttyS0 isn't in use, continuing");
        break;
      },
      Err(e) => LOG_FATAL!("Error checking ttyS0 usage: {}", e),
    }
  }
}