use std::fs::write;
use std::path::Path;
use wif::search::search_in_files;

#[test]
fn test_word_found_in_file() {
    let file_path = "./test_file.rs";
    let content = "\
fn main() {\n\
    println!(\"Hello world\");\n\
    Println!(\"Hello world\");\n\
    // target_word\n\
}\n";
    write(file_path, content).expect("Failed to create test file");

    let result = search_in_files("target_word", "rs", true, true); // word, ext, all, ignore_case
    assert!(result.is_ok());

    std::fs::remove_file(file_path).expect("Failed to delete test file");
}

#[test]
fn test_search_word_bob_found() {
    let file_path = "./test_bob.rs";
    let content = r#"
fn main() {
    let name = "Bob";
    println!("{}", name);
    // bob is a name
}
"#;
    write(file_path, content).expect("Failed to create test file");
    // Run the search (case-sensitive, only first match)
    let result = search_in_files("bob", "rs", false, false);
    assert!(result.is_ok());

    // The word "bob" in comment should be found on line 5
    // let output = result.unwrap();

    // In current version, search_in_files prints to stdout and returns nothing.
    // So if you want to test the internals, test `find_occurrences` directly.
    let lines = wif::search::find_occurrences(Path::new(file_path), "bob", false).expect("Search failed");

    assert_eq!(lines, vec![5]);

    // Clean up
    std::fs::remove_file(file_path).expect("Failed to delete test file");
}
