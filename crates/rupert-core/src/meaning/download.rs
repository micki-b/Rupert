//! Downloading the meaning model (#114) from Hugging Face, once, when
//! search by meaning is turned on. Nothing about the library is sent: it's
//! a plain download of public files, pinned to one revision and checked
//! against their SHA-256.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::{MODEL, ModelFile};
use crate::error::{Error, Result};
use crate::i18n::trf;

/// Downloads whatever of the model isn't in `dir` yet. `progress` gets the
/// bytes done of the whole download; `cancel` stops it (`Error::Cancelled`).
pub fn download(dir: &Path, cancel: &AtomicBool, mut progress: impl FnMut(u64, u64)) -> Result<()> {
    fs::create_dir_all(dir)?;
    let total = MODEL.size();
    let mut done = 0;
    for file in MODEL.files {
        let path = dir.join(file.name);
        if fs::metadata(&path).is_ok_and(|m| m.len() == file.size) {
            done += file.size;
            progress(done, total);
            continue;
        }
        let url = format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            MODEL.repo, MODEL.revision, file.name
        );
        fetch(&url, file, &path, cancel, |n| progress(done + n, total))?;
        done += file.size;
    }
    Ok(())
}

fn fetch(
    url: &str,
    file: &ModelFile,
    path: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<()> {
    let failed =
        |e: &dyn std::fmt::Display| Error::Meaning(trf("couldn't download the model: {0}", &[e]));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_body(Some(Duration::from_secs(60)))
        .build()
        .into();
    let response = agent.get(url).call().map_err(|e| failed(&e))?;
    let mut body = response.into_body().into_reader();
    let part = path.with_extension("part");
    let mut out = fs::File::create(&part)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut n = 0u64;
    loop {
        if cancel.load(Ordering::SeqCst) {
            drop(out);
            let _ = fs::remove_file(&part);
            return Err(Error::Cancelled);
        }
        let read = body.read(&mut buf).map_err(|e| failed(&e))?;
        if read == 0 {
            break;
        }
        out.write_all(&buf[..read])?;
        hash.update(&buf[..read]);
        n += read as u64;
        progress(n);
    }
    out.sync_all()?;
    drop(out);
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if n != file.size || got != file.sha256 {
        let _ = fs::remove_file(&part);
        return Err(failed(&format!("{}: unexpected contents", file.name)));
    }
    fs::rename(&part, path)?;
    Ok(())
}
