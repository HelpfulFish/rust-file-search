use std::fs; // Import filesystem module

// Searches for files containing `query` in their name under `dir`.
// This function looks in a directory, finds files whose names contain your search text, and returns their paths as a list.
// Its a simple, non-recursive search (it only looks in the top-level of the given directory).
pub fn search_files(dir: &str, query: &str) -> Vec<String> {
    let mut results = Vec::new(); // Create an empty vector to store results
    if let Ok(entries) = fs::read_dir(dir) {
        // Try to read the directory given by `dir`. If successful, `entries` will be an iterator over the directorys contents.
        for entry in entries.flatten() {
            // Loop through each entry in the directory. `flatten()` skips over any entries that failed to read (e.g., due to permissions).
            let path = entry.path(); // Gets the full path of the current entry.
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                // Gets the filename part (not the whole path) and converts it to a string slice if possible.
                if name.contains(query) {
                    // Checks if the filename contains the search query.
                    results.push(path.display().to_string()); // If it matches, adds the path (as a string) to the results vector.
                }
            }
        }
    }
    results // After checking all entries, returns the vector of matching file paths.
}
