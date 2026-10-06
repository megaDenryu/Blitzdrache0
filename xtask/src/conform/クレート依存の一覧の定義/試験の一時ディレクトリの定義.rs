// 依存検査の試験が作るファイルを、試験ごとのディレクトリへ隔離する。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static 次の番号: AtomicU64 = AtomicU64::new(0);

pub(in crate::conform) struct 試験の一時ディレクトリ(PathBuf);

impl 試験の一時ディレクトリ {
    pub(in crate::conform) fn 作る() -> std::io::Result<Self> {
        let 名前 = format!("blitz-crate-dependencies-{}-{}", std::process::id(), 次の番号.fetch_add(1, Ordering::Relaxed));
        let パス = std::env::temp_dir().join(名前);
        std::fs::create_dir(&パス)?;
        Ok(Self(パス))
    }

    pub(in crate::conform) fn パス(&self) -> &Path {
        &self.0
    }
}

impl Drop for 試験の一時ディレクトリ {
    fn drop(&mut self) {
        if let Err(誤り) = std::fs::remove_dir_all(&self.0) {
            eprintln!("試験の一時ディレクトリ{}を消せなかった: {誤り}", self.0.display());
        }
    }
}
