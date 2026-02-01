mod global;

use global::Logger;

fn main(){
  Logger::init(false);
  LOG!("client");
}