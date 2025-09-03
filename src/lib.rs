/*
  The contents parameter contains a generic lifetime for a single motivation:
  The vector returned will contain parts from content, because of this, we 
  want the return from function lives until contents lives. 
*/

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
  let mut result: Vec<&'a str> = Vec::new();
  
  for line in contents.lines() {
    if line.contains(query) { result.push(line) };
  };

  return result;
}

pub fn search_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
  let query: String = query.to_lowercase();
  let mut result: Vec<&'a str> = Vec::new();

  for line in contents.lines() {
    if line.to_lowercase().contains(&query) {
      result.push(line);
    }
  }

  return result;
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test] 
  fn sensitive_search() {
    let query: &'static str = "duct";
    let contents: &'static str = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

    assert_eq!(vec!["safe, fast, productive."], search(query, contents));
  }

  #[test] 
  fn insensitive_search() {
    let query: &'static str = "dUCt";
    let contents: &'static str = "\
Rust:
safe, fast, productive.
Pick three.";

    assert_eq!(vec!["safe, fast, productive."], 
    search_insensitive(query, contents));
  }
}