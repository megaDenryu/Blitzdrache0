//! @purpose @contract 掃除の対象: 消してよいビルドの中間データフォルダー1つを表す型。役割と対象フォルダーのパスを組で持つ。
//!
//! 役割とパスを裸の対で持ち回らないのは、報告の1行が役割とパスの両方を名指すためである。組で持てば、
//! 役割だけを別の対象のものと取り違えた行を書けない。
//!
//! 消してよいと言えるのは、失うものが「次の1回のビルドが差分でなく全部になること」だけのフォルダーに限る。
//! この型の値を作る場所は`collect`の1箇所であり、そこがその判断を持つ。

use std::path::{Path, PathBuf};

use super::error::掃除Error;
use super::role::掃除の対象の役割;
use super::占める容量def::占める容量;

pub(super) struct 掃除の対象 {
    役割: 掃除の対象の役割,
    パス: PathBuf,
}

impl 掃除の対象 {
    pub(super) fn new(役割: 掃除の対象の役割, パス: PathBuf) -> Self {
        Self { 役割, パス }
    }

    pub(super) fn 実在するか(&self) -> bool {
        self.パス.is_dir()
    }

    pub(super) fn 役割(&self) -> 掃除の対象の役割 {
        self.役割
    }

    pub(super) fn パス(&self) -> &Path {
        &self.パス
    }

    pub(super) fn try_容量を測る(&self) -> Result<占める容量, 掃除Error> {
        占める容量::try_ディレクトリを測る(&self.パス)
    }

    /// @contract @explain フォルダーを丸ごと消す。まだ無いことは破れではない。
    pub(super) fn try_消す(&self) -> Result<(), 掃除Error> {
        match std::fs::remove_dir_all(&self.パス) {
            Err(誤り) if 誤り.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(誤り) => Err(掃除Error::ディレクトリを消せなかった {
                ディレクトリ: self.パス.clone(), 誤り
            }),
            Ok(()) => Ok(()),
        }
    }
}
