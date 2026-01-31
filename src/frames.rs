use std::{fs::{self, File}, io::{self, Read}, path::PathBuf};

pub fn read_frames(path: PathBuf) -> io::Result<Vec<String>> {
    let mut frames = fs::read_dir(path)?
        .flat_map(|x| x.ok())
        .filter(|x| {
            x.metadata()
                .is_ok_and(|x| x.is_file())
        })
        .filter(|x| {
            x.file_name()
                .to_string_lossy()
                .ends_with(".frm")
        })
        .map(|x| {
            let num = x.file_name()
                .to_string_lossy()
                .split(".frm")
                .next()
                .and_then(|x| {
                    x.parse::<usize>()
                        .ok()
                })
                .unwrap_or_default();

            (num, x)
        })
        .map(|(num, x)| {
            let mut str = String::new();

            let mut file =
                File::open(x.path())?;

            file.read_to_string(&mut str)?;

            Ok((num, str)) as io::Result<(usize, String)>
        })
        .try_collect::<Vec<(usize, String)>>()?;

    frames.sort_by(|a, b| a.0.cmp(&b.0));

    frames.into_iter().map(|(_, x)| x)
        .map(Ok)
        .collect()
}
