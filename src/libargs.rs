#![allow(dead_code)]
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(unreachable_code)]
#![allow(unused_mut)]
#![allow(unused_variables)]

use std::env;

pub struct ArgCheck {
  pub args: Vec<String>,
}

impl ArgCheck {
  pub fn new() -> Self {
    ArgCheck {
        args: env::args().collect(),
    }
  }

  // Returns the value after a matched flag, like `--parameter burger`
  pub fn fval(&self, arg: &str, shorthand: &str, param: usize) -> Option<String> {
    for i in 0..self.args.len() {
        if self.args[i] == arg || self.args[i] == shorthand {
            return self.args.get(i + param).cloned();
        }
    }
    None
  }

  // Returns the value from `--parameter=value` or `--parameter value`
  pub fn fequals(&self, arg: &str, shorthand: &str) -> Option<String> {
    for i in 0..self.args.len() {
        let item = &self.args[i];

        // Handle `--parameter=value` and `-s=value` formats properly
        if item.starts_with(arg) || (!shorthand.is_empty() && item.starts_with(shorthand)) {
            if let Some(index) = item.find('=') {
                if &item[..index] == arg || &item[..index] == shorthand {
                    return Some(item[index + 1..].to_string());
                }
            }
        }

        // Handle `--parameter value` format
        if item == arg || (!shorthand.is_empty() && item == shorthand) {
            return self.args.get(i + 1).cloned();
        }
    }
    None
  }

  // Checks if a flag is present (`--flag` or `-f`)
  pub fn fbool(&self, arg: &str, shorthand: &str) -> bool {
    self.args
        .iter()
        .any(|item| item == arg || item == shorthand)
  }

  /*
  String helpers

  These allow us to directly return a String type instead of returning Option<String> and doing
  "complicated" stuff every time we want to access the String inside of an Option<String>.
  
  (more or less an excuse so I can drop the ugly suffix when referencing a flag)
  */

  pub fn fval_str(&self, arg: &str, shorthand: &str, param: usize) -> String {
    self.fval(arg, shorthand, param).unwrap_or_default()
  }

  pub fn fequals_str(&self, arg: &str, shorthand: &str) -> String {
    self.fequals(arg, shorthand).unwrap_or_default()
  }
}