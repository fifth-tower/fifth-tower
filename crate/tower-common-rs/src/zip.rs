use std::{
    fs::{self},
    io::{copy, Seek, Write},
    path::Path,
};

use fs_extra::dir::{self, get_dir_content};
use tower_common::bincode_encode;
use tracing::debug;
use zip::{write::SimpleFileOptions, ZipArchive};

/// 压缩目录,若target目录不存在，自动创建
///```
/// fn main() {
///     zip_dir(Path::new("d:/tmp"), Path::new("d:/tmp.zip"),None);
/// }
/// ```

pub fn zip_dir(
    src_dir: &Path,
    target: &Path,
    aes_password: Option<&str>,
    //return true to include the file, false to exclude it
    include_files: impl Fn(&Path) -> bool,
) {
    {
        let target = target.parent().unwrap();
        if !target.exists() {
            fs::create_dir_all(target).unwrap();
        }
    }
    let zipfile = fs::File::create(target).unwrap();
    let dir = get_dir_content(src_dir).unwrap();
    let include_filter = |files: Vec<String>| {
        files
            .into_iter()
            .filter_map(|d| {
                if include_files(Path::new(&d)) {
                    Some(d)
                } else {
                    None
                }
            })
            .collect::<Vec<String>>()
    };
    zip_dir_internal(
        include_filter(dir.directories),
        include_filter(dir.files),
        src_dir.to_str().unwrap(),
        zipfile,
        aes_password,
    )
    .unwrap();
}

fn zip_dir_internal<T>(
    directories: Vec<String>,
    files: Vec<String>,
    prefix: &str,
    writer: T,
    aes_password: Option<&str>,
) -> zip::result::ZipResult<()>
where
    T: Write + Seek,
{
    let mut zip = zip::ZipWriter::new(writer);
    let mut options =
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    if aes_password.is_some() {
        options = options.with_aes_encryption(zip::AesMode::Aes128, aes_password.unwrap());
    }
    for entry in directories {
        let path = Path::new(&entry);
        let name = path.strip_prefix(Path::new(prefix)).unwrap();

        if name.as_os_str().len() != 0 {
            zip.add_directory_from_path(name, options)?;
        }
    }

    for entry in files {
        let path = Path::new(&entry);
        let name = path.strip_prefix(Path::new(prefix)).unwrap();

        zip.start_file_from_path(name, options)?;
        let content = fs::read(path).unwrap();
        zip.write_all(&content)?;
    }
    zip.finish()?;
    Ok(())
}

///解压缩
/// ```
/// fn main() {
///     unzip(Path::new("d:/tmp.zip"), Path::new("d:/tmp1"),None);
/// }
/// ```
pub fn unzip(zip_path: &Path, target_dir: &Path, aes_password: Option<&str>) {
    //没有满足排除条件的文件，全部解压
    let exclude_filter = |_: &Path| false;

    unzip_with_filter(zip_path, target_dir, aes_password, exclude_filter, true);
}

pub fn unzip_with_filter<P, F>(
    zip_path: P,
    target_dir: P,
    aes_password: Option<&str>,
    //return true to exclude the file, false to include it
    exclude_filter: F,
    over_write: bool,
) where
    F: Fn(&Path) -> bool,
    P: AsRef<Path>,
{
    let target_dir = target_dir.as_ref();
    let zipfile = fs::File::open(zip_path).unwrap();
    let mut zip = ZipArchive::new(zipfile).unwrap();
    if !target_dir.exists() {
        debug!("Creating target directory: {:?}", target_dir);
        fs::create_dir_all(target_dir).unwrap();
    } else {
        if !over_write {
            debug!(
                "Target directory already exists, skipping extraction: {:?}",
                target_dir
            );
            return;
        }
        dir::create_all(target_dir, true).unwrap();
        debug!("Overwriting existing target directory: {:?}", target_dir);
    }
    for i in 0..zip.len() {
        let mut file = if aes_password.is_none() {
            zip.by_index(i).unwrap()
        } else {
            zip.by_index_decrypt(i, aes_password.unwrap().as_bytes())
                .unwrap()
        };
        let outpath = target_dir.join(file.enclosed_name().unwrap());
        if file.is_dir() {
            fs::create_dir_all(&outpath).unwrap();
        } else {
            if exclude_filter(&outpath) {
                continue;
            }
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).unwrap();
                }
            }
            let mut outfile = fs::File::create(&outpath).unwrap();
            copy(&mut file, &mut outfile).unwrap();
        }
    }
}

///复制zip文件到新位置
/// ```
/// fn main() {
///     copy_zip(Path::new("d:/tmp.zip"),None, Path::new("d:/tmp1"),None,|_|true);
/// }
/// ```
/// include_files: return true to include the file, false to exclude it
pub fn copy_zip(
    source_path: &Path,
    source_password: Option<&str>,
    target_dir: &Path,
    target_password: Option<&str>,
    include_files: impl Fn(&Path) -> bool,
) {
    let file_name = source_path.file_name();
    let tmp_dir = target_dir.join("tmp");
    unzip(source_path, &tmp_dir, source_password);
    zip_dir(
        &tmp_dir,
        &target_dir.join(file_name.unwrap()),
        target_password,
        include_files,
    );
    fs::remove_dir_all(&tmp_dir).unwrap();
}

pub fn as_zip_password(text: &str) -> String {
    bincode_encode(format!("$1qW.{}.Xyz1#9", text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zip() {
        zip_dir(
            Path::new(
                "C:/Users/gelye/AppData/Roaming/assitant/resource/record/FQAAAAAAAADmoqblubvopbmuLjvvJrml7bnqbo=",
            ),
            Path::new("d:/tmp.zip"),
            Some("test"),
            |_| true,
        );
    }
    #[test]
    fn test_unzip() {
        unzip(
            Path::new("D:/project/assitant/target/tmp.zip"),
            Path::new("D:/project/assitant/target/tmp"),
            Some("test"),
        );
    }
    #[test]
    fn test_password() {
        let user_id = "test_user";
        let password = as_zip_password(user_id);
        println!(
            "Password for {}: {},len:{}",
            user_id,
            password,
            password.len()
        );
    }
}
