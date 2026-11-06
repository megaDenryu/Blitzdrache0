//! 大域世界の構造・高さ格子の読み書き。持つのは大域世界配下の2ファイルのパスだけであり、チャンク側のパスには触れない。
//! 私有のフィールドが触るパスを限る部分構造であり、ファイル保管庫が大域世界の口を1行ずつ委譲する(参照: `~/.claude/skills/rust/SKILL.md` の「9.2 100行を超えそうなときの再設計」)。

use blitz_file::絶対ファイルパス;

use super::jsonの入出力::{try_json構造体を保存する, try_json構造体を読む, try_バイナリを保存する, try_バイナリを読む};
use super::編集データディレクトリdef::編集データディレクトリ;
use crate::resource::{マザーハイトマップ, 大域世界構造, 読み込んだ大域世界構造の版};
use crate::storage::{保存要求Error, 読み込みError};

/// 大域世界の保管係とは、大域世界の構造と高さ格子の2つの正本のファイルを読み書きする係のことである。
#[derive(Clone)]
pub(super) struct 大域世界の保管係 {
    構造のファイル: 絶対ファイルパス,
    高さ格子のファイル: 絶対ファイルパス,
}

impl 大域世界の保管係 {
    pub(super) fn new(ディレクトリ: &編集データディレクトリ) -> Self {
        Self {
            構造のファイル: ディレクトリ.大域世界構造のファイル().clone(),
            高さ格子のファイル: ディレクトリ.大域世界高さ格子のファイル().clone(),
        }
    }

    /// 保存済みのJSONは広域道路が1本だけだった頃の形のこともあるため、版を判別してから最新の形へ変換する
    /// (参照: `resource/大域世界構造の版.rs`)。
    pub(super) fn try_構造を読む(&self) -> Result<Option<大域世界構造>, 読み込みError> {
        let 読み込んだ版: Option<読み込んだ大域世界構造の版> = try_json構造体を読む(&self.構造のファイル)?;
        Ok(読み込んだ版.map(読み込んだ大域世界構造の版::into最新の形))
    }

    pub(super) fn try_構造を検証して保存する(&self, データ: 大域世界構造) -> Result<(), 保存要求Error> {
        データ.check()?;
        try_json構造体を保存する(&self.構造のファイル, &データ)
    }

    pub(super) fn try_高さ格子を読む(&self) -> Result<Option<Vec<u8>>, 読み込みError> {
        try_バイナリを読む(&self.高さ格子のファイル)
    }

    pub(super) fn try_高さ格子を検証して保存する(&self, 格子: マザーハイトマップ) -> Result<(), 保存要求Error> {
        try_バイナリを保存する(&self.高さ格子のファイル, 格子.バイト列())
    }
}
