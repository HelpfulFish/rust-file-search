use rust_file_search::search_files;
use std::env;
use std::fs::{self, File};

#[test]
fn test_search_files_finds_file() {
    // Arrage: create a temp directory and file
    let tmp_dir = env::temp_dir().join("rust_file_search_test");
    fs::create_dir_all(&tmp_dir).unwrap();
    let file_path = tmp_dir.join("my_test_file.txt");
    File::create(&file_path).unwrap();

    // Act
    let results = search_files(tmp_dir.to_str().unwrap(), "my_test_file");

    // Assert
    assert!(results.iter().any(|f| f.contains("my_test_file.txt")));

    // Cleanup
    fs::remove_file(&file_path).unwrap();
    fs::remove_dir_all(&tmp_dir).unwrap();
}
