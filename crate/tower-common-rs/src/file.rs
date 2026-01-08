use std::{fs::File, io::Write, path::Path};

use fs_extra::{
    copy_items,
    dir::{self, get_dir_content2, DirOptions},
    file::{self},
};

///depth=1表示当前目录
pub fn get_dirs(dir: String, depth: u64, include_parent: bool) -> Vec<String> {
    let mut options = DirOptions::new();
    options.depth = depth;

    let mut dir_content = get_dir_content2(dir, &options).unwrap();

    if include_parent {
        dir_content.directories
    } else {
        dir_content.directories.drain(1..).collect()
    }
}
///depth=1表示当前目录
pub fn get_files(dir: String, depth: u64) -> Vec<String> {
    let mut options = DirOptions::new();
    options.depth = depth;

    get_dir_content2(dir, &options).map_or(vec![], |dir| dir.files)
}

pub fn get_file_name(path: &str) -> String {
    let path = Path::new(&path);
    path.file_name().unwrap().to_string_lossy().to_string()
}

///删除一个文件
pub fn delete_file(file_path: String) {
    file::remove(file_path).unwrap();
}
///target为目录
pub fn copy_file(source: String, target: String, skip_exist: bool) {
    let mut options = dir::CopyOptions::new();
    if skip_exist {
        options.skip_exist = true;
    } else {
        options.overwrite = true;
    }
    copy_items(&vec![source], target, &options).unwrap();
}

///将bytes写入file
pub fn bytes_to_file<P>(path: P, data: &[u8], overwrite: bool)
where
    P: AsRef<Path>,
{
    let path = path.as_ref();
    if !overwrite && path.exists() {
        return;
    }
    if let Some(path) = path.parent() {
        dir::create_all(path, false).unwrap();
    }
    let mut zip = File::create(path).unwrap();
    zip.write_all(data).unwrap();
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use fs_extra::dir::{
        create_all, get_dir_content, get_dir_content2, ls, DirEntryAttr, DirOptions,
    };

    #[test]
    fn test_get_dir_content2() {
        let mut options = DirOptions::new();
        options.depth = 1;
        let dir_content = get_dir_content2("D:/project/assitant/crate/flow", &options).unwrap();
        for directory in dir_content.directories {
            println!("{}", directory); // print directory path
        }
        for file in dir_content.files {
            println!("{}", file); // print directory path
        }
    }

    #[test]
    fn test_ls() {
        let mut config = HashSet::new();
        config.insert(DirEntryAttr::FullName);
        let dir_content = ls("D:/project/assitant/crate", &config).unwrap();
        for directory in dir_content.items {
            println!("{:?}", directory.keys().len()); // print directory path
        }
    }

    #[test]
    fn test_create() {
        create_all("./a/b/c", true).unwrap();
    }

    #[test]
    fn test_delete() {
        delete_file("./a".into());
    }
    #[test]
    fn test_get_dir_content() {
        for dir in get_dirs("c:/zip".to_string(), 1, true) {
            println!("{}", dir)
        }
    }
    #[test]
    fn test_get_file() {
        println!(
            "{:?}",
            get_files("D:/project/assitant/crate/flow".into(), 1)
        );
    }
}
