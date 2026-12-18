//! @explain @contract @see 待ち受け範囲の設定: 人が編集する起動が利用者ごとの設定のファイル(パネルの並べ方のファイルとは別のファイル)に保存する、Web ゲートウェイの待ち受け範囲と、そのファイルへの読み書き。
//!
//! 既定は「同じネットワーク」である。ポートは保存せず、プロジェクトの識別子から決める(`イベントループの受け手def/web配信def/プロジェクトのポートの計算`)。
//! 保存の形(保存の形のバージョンの欄つきの JSON)は子のモジュール `待ち受け範囲の設定の保存の形` が持ち、型の値へ直すのはその境界だけである。層4の Web の画面が見せて適用する語(設定と待ち受け範囲)との変換は、子のモジュール `画面の設定との変換` が持つ。書き込みは一時ファイル経由の書き込み(`blitz_file`)で行うため、書く途中で終了しても、前の設定か新しい設定のどちらかが残る。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「設定(U3b)」、`_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断7」。

#[path = "待ち受け範囲の設定def/待ち受け範囲の設定の保存の形def.rs"]
mod 待ち受け範囲の設定の保存の形def;
#[path = "待ち受け範囲の設定def/画面の設定との変換def.rs"]
mod 画面の設定との変換def;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 書き戻した結果, 絶対ファイルパス, 自動で書き戻すファイル, 読めなかった理由Kind, 読めなかった理由の判定};
use blitz_editor_gateway::{ポートの方式, 待ち受けの設定, 待ち受け範囲};
use blitz_form_version_json::JSONのparseError;
use thiserror::Error;

use 待ち受け範囲の設定の保存の形def::待ち受け範囲の設定の保存の形;
pub(crate) use 画面の設定との変換def::to画面の待ち受け範囲;

/// @proof @explain 待ち受け範囲の設定とは、利用者が選んで保存する、Web ゲートウェイの待ち受け範囲のことである。ゲートウェイへ渡す `待ち受けの設定` は、この範囲にプロジェクトのポートの方式を組んで作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 待ち受け範囲の設定 {
    範囲: 待ち受け範囲,
}

impl M不変Data for 待ち受け範囲の設定 {}
impl MValueObject for 待ち受け範囲の設定 {}

/// @proof 待ち受け範囲の設定のreadErrorとは、設定のファイルがあるのに読めなかった理由(ファイルを読めない・内容を読めない・保存の形のバージョンが違う)のことである。
#[derive(Debug, Error)]
pub(crate) enum 待ち受け範囲の設定のreadError {
    #[error("設定のファイルを読めなかった: {0}")]
    ファイルを読めなかった(std::io::Error),
    #[error("設定の内容を読めなかった: {0}")]
    内容を読めなかった(#[from] JSONのparseError),
    #[error("設定のファイルの保存の形のバージョンが合わない: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
}

#[derive(Debug, Error)]
pub(crate) enum 待ち受け範囲の設定のwriteError {
    #[error("OS が利用者の設定フォルダーを答えなかったため、保存先が無い")]
    保存先が無い,
    #[error("設定のファイルをまだ読んでいないため、書き戻さない")]
    まだ読んでいない,
    #[error("設定のファイルへ書けなかった: {0}")]
    ファイルへ書けなかった(std::io::Error),
    #[error("読んだ設定のファイルを保存の形のバージョンの違いで断ったため、この起動のあいだは書き戻さない。適用した設定は、この起動のあいだだけ効く")]
    新バージョンのため書き戻し見送り,
    #[error("設定のファイルを読めなかったため、この起動のあいだは書き戻さない。適用した設定は、この起動のあいだだけ効く")]
    入出力に失敗したため書き戻さない,
}

impl 読めなかった理由の判定 for 待ち受け範囲の設定のreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::ファイルを読めなかった(_) => 読めなかった理由Kind::入出力失敗,
            Self::内容を読めなかった(_) => 読めなかった理由Kind::内容破損,
        }
    }
}

impl Default for 待ち受け範囲の設定 {
    fn default() -> Self {
        Self::from範囲(待ち受け範囲::同じネットワーク)
    }
}

impl 待ち受け範囲の設定 {
    pub(crate) fn from範囲(範囲: 待ち受け範囲) -> Self {
        Self { 範囲 }
    }

    pub(crate) fn 範囲(&self) -> 待ち受け範囲 {
        self.範囲
    }

    pub(crate) fn to待ち受けの設定(&self, ポートの方式: ポートの方式) -> 待ち受けの設定 {
        待ち受けの設定::new(self.範囲, ポートの方式)
    }

    /// @explain 設定のファイルから読む。ファイルが無ければ、まだ保存していないとして無いを返す。ファイルがあるのに読めなければ理由を返す。
    pub(crate) fn try_read設定のファイル(パス: &絶対ファイルパス) -> Result<Option<Self>, 待ち受け範囲の設定のreadError> {
        match パス.try_readバイト列() {
            Ok(内容) => Self::try_from保存した内容(&内容).map(Some),
            Err(エラー) if エラー.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(エラー) => Err(待ち受け範囲の設定のreadError::ファイルを読めなかった(エラー)),
        }
    }

    /// @explain @contract 書き戻すファイルへ、書き戻してよいなら、一時ファイル経由で書く。設定のディレクトリが無ければ作る。書いたか、読んだときに新しいバージョンで断ったか入出力に失敗したために書かなかったかを返す。
    pub(crate) fn try_write設定のファイル(&self, ファイル: &自動で書き戻すファイル) -> Result<書き戻した結果, 待ち受け範囲の設定のwriteError> {
        ファイル.try_write(&self.to保存する内容()).map_err(待ち受け範囲の設定のwriteError::ファイルへ書けなかった)
    }

    // @explain 保存する内容(読み書きするバージョンの組を付けた JSON のバイト列)。
    fn to保存する内容(&self) -> Vec<u8> {
        待ち受け範囲の設定の保存の形::from設定(self).to_jsonバイト列()
    }

    // @explain 保存した内容から読む。内容が壊れているか、読み書きするバージョンと違うなら理由を返す。
    fn try_from保存した内容(内容: &[u8]) -> Result<Self, 待ち受け範囲の設定のreadError> {
        待ち受け範囲の設定の保存の形::try_from_jsonバイト列(内容)
    }
}
