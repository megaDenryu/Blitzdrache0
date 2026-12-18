//! @explain @purpose @see コマンドの指し先の解決係: 1つの楽曲を借りて、操作コマンドが指すトラック・パターン・節・進行が
//! 実在するかを答える型。
//!
//! 楽曲を借りて型に保持させるのは、各コマンドの確認処理が楽曲を引数で持ち回らずに済むようにするためである
//! (`.claude/GlobalAI/rules/設計.md` の「操作の所有者を外部引数にしない」)。ここが答えるのは指し先が実在するかどうかだけであり、
//! コマンドを楽曲へ適用する実装は持たない(参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断1」)。

use crate::resource::music::進行の名簿::進行の名簿;
use crate::resource::検証error::資源の確認Error;
use crate::resource::{コード進行参照, トラック定義, パターン, パターンID, 楽曲};

pub(super) struct コマンドの指し先の解決係<'楽曲の借り> {
    対象の楽曲: &'楽曲の借り 楽曲,
}

impl<'楽曲の借り> コマンドの指し先の解決係<'楽曲の借り> {
    pub(super) fn from楽曲(対象の楽曲: &'楽曲の借り 楽曲) -> Self {
        Self { 対象の楽曲 }
    }

    /// @purpose 位置で指したトラックを取得する。楽器の組み合わせの検査が取得したトラックの種類を要するため、位置の判定だけでなく本体を返す。
    pub(super) fn try_findトラック(&self, トラックの位置: u32) -> Result<&トラック定義, 資源の確認Error> {
        let 位置 = usize::try_from(トラックの位置).unwrap_or(usize::MAX);
        self.対象の楽曲.トラック構成.get(位置).ok_or(資源の確認Error::整数が範囲外 {
            フィールド名: "楽曲編集コマンド.トラックの位置",
            値: i64::from(トラックの位置),
            最小: 0,
            最大: 上限の位置(self.対象の楽曲.トラック構成.len()),
        })
    }

    pub(super) fn try_findパターン(&self, 名乗り: &パターンID) -> Result<&パターン, 資源の確認Error> {
        self.対象の楽曲.パターン一覧.iter().find(|パターン| &パターン.名乗り == 名乗り).ok_or_else(|| 資源の確認Error::参照先が存在しない {
            フィールド名: "楽曲編集コマンド.パターンの名乗り",
            値: 名乗り.文字列().to_string(),
        })
    }

    /// @contract @purpose 追加のコマンドは、まだ使われていない名乗りだけを受け入れる。既にある名乗りを通すと、どちらのパターンを指すか決まらなくなる。
    pub(super) fn check名乗りが未使用であること(&self, 名乗り: &パターンID) -> Result<(), 資源の確認Error> {
        if self.try_findパターン(名乗り).is_err() {
            return Ok(());
        }
        Err(資源の確認Error::名前が重複している {
            フィールド名: "楽曲編集コマンド.パターンの名乗り",
            値: 名乗り.文字列().to_string(),
        })
    }

    pub(super) fn check節の位置が曲構成の内側であること(&self, 節の位置: u32) -> Result<(), 資源の確認Error> {
        let 位置 = usize::try_from(節の位置).unwrap_or(usize::MAX);
        if 位置 < self.対象の楽曲.曲構成.len() {
            return Ok(());
        }
        Err(資源の確認Error::整数が範囲外 {
            フィールド名: "楽曲編集コマンド.節の位置",
            値: i64::from(節の位置),
            最小: 0,
            最大: 上限の位置(self.対象の楽曲.曲構成.len()),
        })
    }

    /// @contract 挿入は末尾への追加も兼ねるため、内側の判定と違い曲構成の長さそのものも受け入れる。
    pub(super) fn check節の挿入位置が曲構成の範囲内であること(&self, 節の位置: u32) -> Result<(), 資源の確認Error> {
        let 位置 = usize::try_from(節の位置).unwrap_or(usize::MAX);
        if 位置 <= self.対象の楽曲.曲構成.len() {
            return Ok(());
        }
        Err(資源の確認Error::整数が範囲外 {
            フィールド名: "楽曲編集コマンド.節の位置",
            値: i64::from(節の位置),
            最小: 0,
            最大: i64::try_from(self.対象の楽曲.曲構成.len()).unwrap_or(i64::MAX),
        })
    }

    pub(super) fn check進行の参照が解決できること(&self, 参照: &コード進行参照) -> Result<(), 資源の確認Error> {
        進行の名簿::try_from独自進行一覧(&self.対象の楽曲.独自進行一覧)?.check参照が解決できること(参照)
    }

    pub(super) fn check独自の進行が実在すること(&self, 名前: &str) -> Result<(), 資源の確認Error> {
        if self.対象の楽曲.独自進行一覧.iter().any(|進行| 進行.名前 == 名前) {
            return Ok(());
        }
        Err(資源の確認Error::参照先が存在しない {
            フィールド名: "楽曲編集コマンド.独自の進行の名前",
            値: 名前.to_string(),
        })
    }
}

/// @explain 件数から、指せる位置の上限を出す。0件のときは指せる位置が無いため、エラー文の上限は-1になる。
fn 上限の位置(件数: usize) -> i64 {
    i64::try_from(件数).unwrap_or(i64::MAX) - 1
}
