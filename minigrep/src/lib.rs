pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut matches = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            matches.push(line);
        }
    }

    matches
}
pub fn search_ci<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = String::from(query).to_lowercase();
    let mut matches = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            matches.push(line);
        }
    }

    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn two_results() {
        let query = "duck";
        let contents = "ducklings\nare the young of\nducks";

        assert_eq!(vec!["ducklings", "ducks"], search(query, contents));
    }

    #[test]
    fn zero_results() {
        let query = "duck";
        let contents = "programmers use a technique with a rubber toy to debug code";

        assert_eq!(Vec::<&str>::new(), search(query, contents));
    }

    #[test]
    fn ci_one_result() {
        let query = "duct";
        let contents = "\
Rust:
SAFE, FAST, PRODUCTIVE.
Pick three.";

        assert_eq!(vec!["SAFE, FAST, PRODUCTIVE."], search_ci(query, contents));
    }

    #[test]
    fn ci_two_results() {
        let query = "duck";
        let contents = "DUCKLINGS\nARE THE YOUNG OF\nDUCKS";

        assert_eq!(vec!["DUCKLINGS", "DUCKS"], search_ci(query, contents));
    }

    #[test]
    fn ci_zero_results() {
        let query = "duck";
        let contents = "PROGRAMMERS USE A TECHNIQUE WITH A RUBBER TOY TO DEBUG CODE";

        assert_eq!(Vec::<&str>::new(), search_ci(query, contents));
    }
}
