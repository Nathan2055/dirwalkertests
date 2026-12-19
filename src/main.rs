use anyhow::{Context, Result, bail};
use rustix::fs::{FileType, Mode, OFlags, lstat, open};
use rustix::io::{Errno, retry_on_intr};
use std::{
    collections::HashSet,
    env::args_os,
    ffi::{OsStr, OsString},
    path::{Component, Path, PathBuf},
    sync::Arc,
};
use tinyvec::{ArrayVec, array_vec};
use tinyvec::TinyVec;

fn main() -> Result<()> {
    let mut intern_set: HashSet<Arc<OsStr>> = HashSet::new();

    let initial_string = OsString::from("Test string");
    println!("Initial string: {}", initial_string.display());
    let string_box: Box<OsStr> = OsString::from("Test string").into_boxed_os_str();
    let string_arc: Arc<OsStr> = Arc::from(string_box);
    println!("Arc string: {}", string_arc.display());

    let string_arc_ref = Arc::as_ref(&string_arc);
    let string_arc_ref_ptr: *const OsStr = string_arc_ref;
    println!("Initial Arc address: {}", string_arc_ref_ptr.addr());

    intern_set.insert(string_arc);

    println!("Hash set: {intern_set:?}");

    let initial_string_ref: &OsStr = initial_string.as_os_str();
    let initial_string_ref_ptr: *const OsStr = initial_string_ref;
    println!("Ref address: {}", initial_string_ref_ptr.addr());

    let extracted_ref = intern_set
        .get(initial_string_ref)
        .expect("Didn't extract Arc");
    let new_ref = Arc::clone(extracted_ref);
    println!("Arc strong count: {}", Arc::strong_count(&new_ref));
    println!("Arc weak count: {}", Arc::weak_count(&new_ref));

    let new_ref_ref = Arc::as_ref(&new_ref);
    let new_ref_ref_ptr: *const OsStr = new_ref_ref;
    println!("Arc address (AsRef): {}", new_ref_ref_ptr.addr());

    let new_ref_ref_deref = &*new_ref;
    let new_ref_ref_deref_ptr: *const OsStr = new_ref_ref_deref;
    println!("Arc address (Deref): {}", new_ref_ref_deref_ptr.addr());

    let initial_string_ref_ptr: *const OsStr = initial_string_ref;
    println!("Confirm ref address: {}", initial_string_ref_ptr.addr());

    println!();

    drop(intern_set);

    println!("Arc strong count: {}", Arc::strong_count(&new_ref));
    println!("Arc weak count: {}", Arc::weak_count(&new_ref));

    let new_ref_ref = Arc::as_ref(&new_ref);
    let new_ref_ref_ptr: *const OsStr = new_ref_ref;
    println!("Arc address (AsRef): {}", new_ref_ref_ptr.addr());

    let new_ref_ref_deref = &*new_ref;
    let new_ref_ref_deref_ptr: *const OsStr = new_ref_ref_deref;
    println!("Arc address (Deref): {}", new_ref_ref_deref_ptr.addr());

    let initial_string_ref_ptr: *const OsStr = initial_string_ref;
    println!("Confirm ref address: {}", initial_string_ref_ptr.addr());

    println!();

    let size_arc_static = std::mem::size_of::<Arc<OsStr>>();
    println!("size_arc_static: {}", size_arc_static);
    let size_arc_ref_static = std::mem::size_of::<&Arc<OsStr>>();
    println!("size_arc_ref_static: {}", size_arc_ref_static);
    let size_ref_static = std::mem::size_of::<&OsStr>();
    println!("size_ref_static: {}", size_ref_static);

    let size_arc = std::mem::size_of_val(&new_ref);
    println!("size_arc: {}", size_arc);
    let size_ref = std::mem::size_of_val(&new_ref_ref);
    println!("size_ref: {}", size_ref);
    let size_ptr = std::mem::size_of_val(&new_ref_ref_ptr);
    println!("size_ptr: {}", size_ptr);

    println!();

    let size_arc_u8_static = std::mem::size_of::<Arc<u8>>();
    println!("size_arc_u8_static: {}", size_arc_u8_static);

    println!();

    let size_arc_array_7 = std::mem::size_of::<[u8; 7]>();
    println!("size_arc_array_7: {}", size_arc_array_7);

    let size_arc_array_8 = std::mem::size_of::<[u8; 8]>();
    println!("size_arc_array_8: {}", size_arc_array_8);

    println!();

    // size == 24
    let size_arc_vec = std::mem::size_of::<Vec<u8>>();
    println!("size_arc_vec: {}", size_arc_vec);

    // size == 8
    let size_arc_box = std::mem::size_of::<Box<u8>>();
    println!("size_arc_box: {}", size_arc_box);

    // size == 16
    let size_arc_box_slice = std::mem::size_of::<Box<[u8]>>();
    println!("size_arc_box_slice: {}", size_arc_box_slice);

    // size == 8
    let size_arc_array_8 = std::mem::size_of::<[u8; 8]>();
    println!("size_arc_array_8: {}", size_arc_array_8);

    println!();

    // size == 24
    let size_arc_minivec = std::mem::size_of::<MiniVec>();
    println!("size_arc_minivec: {}", size_arc_minivec);

    // size == 16
    let size_arc_minivec2 = std::mem::size_of::<MiniVec2>();
    println!("size_arc_minivec2: {}", size_arc_minivec2);

    /*
    let size_arc_minivec_inline = std::mem::size_of::<MiniVec::Inline>();
    println!("size_arc_minivec_inline: {}", size_arc_minivec_inline);
    */

    println!();

    let size_arc_array_7 = std::mem::size_of::<[u8; 7]>();
    println!("size_arc_array_7: {}", size_arc_array_7);

    let size_arc_array_8 = std::mem::size_of::<[u8; 8]>();
    println!("size_arc_array_8: {}", size_arc_array_8);

    let size_arc_array_16 = std::mem::size_of::<[u8; 16]>();
    println!("size_arc_array_16: {}", size_arc_array_16);

    println!();

    /*
    let some_ints: ArrayVec<[u8; 4]> = array_vec!([u8; 4] => 1, 2, 3);
    */

    let size_arrayvec = std::mem::size_of::<ArrayVec<[u8; 4]>>();
    println!("size_arrayvec: {}", size_arrayvec);

    let size_tinyvec = std::mem::size_of::<TinyVec<[u8; 4]>>();
    println!("size_tinyvec: {}", size_tinyvec);

    let size_tinyvec_8 = std::mem::size_of::<TinyVec<[u8; 8]>>();
    println!("size_tinyvec_8: {}", size_tinyvec_8);

    let size_tinyvec_9 = std::mem::size_of::<TinyVec<[u8; 9]>>();
    println!("size_tinyvec_9: {}", size_tinyvec_9);

    let size_tinyvec_10 = std::mem::size_of::<TinyVec<[u8; 10]>>();
    println!("size_tinyvec_10: {}", size_tinyvec_10);

    let size_tinyvec_11 = std::mem::size_of::<TinyVec<[u8; 11]>>();
    println!("size_tinyvec_11: {}", size_tinyvec_11);

    let size_tinyvec_12 = std::mem::size_of::<TinyVec<[u8; 12]>>();
    println!("size_tinyvec_12: {}", size_tinyvec_12);

    // size == 24
    let size_tinyvec_13 = std::mem::size_of::<TinyVec<[u8; 13]>>();
    println!("size_tinyvec_13: {}", size_tinyvec_13);

    // size == 24
    let size_tinyvec_14 = std::mem::size_of::<TinyVec<[u8; 14]>>();
    println!("size_tinyvec_14: {}", size_tinyvec_14);

    // size == 32
    let size_tinyvec_15 = std::mem::size_of::<TinyVec<[u8; 15]>>();
    println!("size_tinyvec_15: {}", size_tinyvec_15);

    let size_tinyvec_16 = std::mem::size_of::<TinyVec<[u8; 16]>>();
    println!("size_tinyvec_16: {}", size_tinyvec_16);

    let size_tinyvec_17 = std::mem::size_of::<TinyVec<[u8; 17]>>();
    println!("size_tinyvec_17: {}", size_tinyvec_17);

    println!();

    // size == 8
    let size_arc = std::mem::size_of::<Arc<u8>>();
    println!("size_arc: {}", size_arc);

    // size == 8
    let size_arc_vec = std::mem::size_of::<Arc<Vec<u8>>>();
    println!("size_arc_vec: {}", size_arc_vec);

    // size == 8
    let size_arc_box = std::mem::size_of::<Arc<Box<u8>>>();
    println!("size_arc_box: {}", size_arc_box);

    // size == 8
    let size_arc_box_slice = std::mem::size_of::<Arc<Box<[u8]>>>();
    println!("size_arc_box_slice: {}", size_arc_box_slice);

    // size == 16
    let size_arc_slice = std::mem::size_of::<Arc<[u8]>>();
    println!("size_arc_slice: {}", size_arc_slice);

    // size == 16
    let size_arc_str = std::mem::size_of::<Arc<str>>();
    println!("size_arc_str: {}", size_arc_str);

    // size == 8
    let size_arc_box_str = std::mem::size_of::<Arc<Box<str>>>();
    println!("size_arc_box_str: {}", size_arc_box_str);

    println!();

    // size == 8
    let size_arc_tinyvec14 = std::mem::size_of::<Arc<TinyVec<[u8; 14]>>>();
    println!("size_arc_tinyvec14: {}", size_arc_tinyvec14);

    // size == 8
    let size_arc_tinyvec15 = std::mem::size_of::<Arc<TinyVec<[u8; 15]>>>();
    println!("size_arc_tinyvec15: {}", size_arc_tinyvec15);

    println!();

    println!("Hello, world!");

    println!();

    let original_path = PathBuf::from(
        args_os()
            .collect::<Vec<_>>()
            .get(1)
            .context("No path specified on command line")?
            .clone(),
    );

    println!("Original path: {}", original_path.display());

    let new_path = get_path_from_args()?;

    println!("Normalized path: {}", new_path.display());

    Ok(())
}

// Extract a path from the command line arguments
fn get_path_from_args() -> Result<Box<Path>> {
    let path = PathBuf::from(
        args_os()
            .collect::<Vec<_>>()
            .get(1)
            .context("No path specified on command line")?
            .clone(),
    );

    check_if_dir(&path)?;

    let path = normalize_path_by_parts(&path)
        .with_context(|| format!("Failed to normalize path {}", path.as_path().display()))?;

    check_if_dir(&path)?;

    Ok(path.into_boxed_path())
}

// Normalizes a path completely by breaking it into parts
fn normalize_path_by_parts(input: &Path) -> Result<PathBuf> {
    let inode1_orig = get_inode(&input)?;

    let canon = input
        .canonicalize()
        .with_context(|| format!("Failed initial canonicalization of {}", input.display()))?;
    let inode2_canon = get_inode(&canon)?;

    if inode1_orig != inode2_canon {
        bail!(
            "Initial canonicalization of {} pointed to different file",
            input.display()
        );
    }

    let mut items = Vec::with_capacity(canon.components().count());
    for part in canon.components() {
        match part {
            Component::Prefix(_) => bail!("Unexpected Windows path prefix encountered"),
            Component::CurDir => bail!("Unexpected reference to current directory encountered"),
            Component::ParentDir => bail!("Unexpected reference to parent directory encountered"),
            Component::RootDir => {
                items.push(OsString::from(""));
            }
            Component::Normal(part_os_str) => {
                items.push(part_os_str.to_owned());
            }
        }
    }
    let mut rebuild = OsString::with_capacity(canon.as_os_str().len());
    for part in items {
        rebuild.push(part.as_os_str());
        rebuild.push("/");
    }
    rebuild.shrink_to_fit();
    let rebuild = PathBuf::from(rebuild);
    let inode3_rebuild = get_inode(&rebuild)?;

    if inode1_orig != inode3_rebuild {
        bail!(
            "Full canonicalization of {} pointed to different file",
            input.display()
        );
    }

    Ok(rebuild)
}

// Gets the inode value for a given path
fn get_inode(path: &Path) -> Result<u64> {
    retry_on_intr(|| lstat(path))
        .map(|md| md.st_ino)
        .with_context(|| format!("Failed to stat {}", path.display()))
        .with_context(|| format!("Failed to get inode of {}", path.display()))
}

// Checks if a path is a directory
fn check_if_dir(path: &Path) -> Result<()> {
    let success = retry_on_intr(|| {
        open(
            path,
            OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
    })
    .is_ok();

    match success {
        true => {
            return Ok(());
        }
        false => {
            let file_type = {
                match retry_on_intr(|| lstat(path)) {
                    Ok(md) => FileType::from_raw_mode(md.st_mode),
                    Err(Errno::NOENT) => {
                        bail!("Path {} does not exist", path.display());
                    }
                    Err(_) => {
                        bail!("Failed to stat {}", path.display());
                    }
                }
            };
            if file_type.is_dir() {
                bail!("Failed to read directory at path {}", path.display());
            } else if file_type.is_file() {
                bail!("Path {} is a file", path.display());
            } else if file_type.is_symlink() {
                bail!("Path {} is a symlink", path.display());
            } else {
                bail!("Failed to access path {}", path.display());
            }
        }
    }
}

enum PathPart {
    RootDir,
    NormalDir(Box<OsStr>),
    WindowsPrefix(Box<OsStr>),
}

fn comp_to_part(orig: Component) -> PathPart {
    match orig {
        Component::Prefix(prefix_component) => PathPart::WindowsPrefix(
            prefix_component
                .as_os_str()
                .to_os_string()
                .into_boxed_os_str(),
        ),
        Component::RootDir => PathPart::RootDir,
        Component::CurDir => {
            unreachable!()
        }
        Component::ParentDir => {
            unreachable!()
        }
        Component::Normal(normal_component) => {
            PathPart::NormalDir(normal_component.to_os_string().into_boxed_os_str())
        }
    }
}

struct InternedPathParts {
    map: HashSet<Arc<OsStr>>,
}

pub enum MiniVec {
    Inline([u8; 8]),
    Heap(Vec<u8>),
}

pub enum MiniVec2 {
    Inline([u8; 8]),
    Heap(Box<[u8]>),
}

pub enum MiniVec3 {
    Inline([u8; 8]),
    Heap(Box<[u8]>),
}
