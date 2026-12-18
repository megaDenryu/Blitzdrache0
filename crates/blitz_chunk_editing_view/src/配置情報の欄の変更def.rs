//! @explain @purpose @see 配置情報の欄の変更: インスペクターの配置情報の欄を確定したときにパネルから出る、対象の物と欄の変更の組。
//! 対象は、欄を描いた時点の選んでいる配置情報であり、コマンドはその物へ作る。確定と一覧の行の選択が同じフレームに来ても、別の物へ確定しないためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「インスペクター」の3。

use blitz_chunk_editing_core::{世界のファイル, 世界のファイルCommand, 選んでいる配置情報, 配置情報のコマンドの生成Error, 配置情報の欄};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::欄の変更;

/// @explain 配置情報の欄の変更とは、欄を描いた時点で選んでいた配置情報と、その物のインスペクターの欄の変更の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 配置情報の欄の変更 {
    対象: 選んでいる配置情報,
    変更: 欄の変更<配置情報の欄>,
}

impl M不変Data for 配置情報の欄の変更 {}
impl MValueObject for 配置情報の欄の変更 {}

impl 配置情報の欄の変更 {
    pub fn new(対象: 選んでいる配置情報, 変更: 欄の変更<配置情報の欄>) -> Self {
        Self { 対象, 変更 }
    }

    /// @explain 欄を描いた時点で選んでいた配置情報。
    pub fn 対象(&self) -> &選んでいる配置情報 {
        &self.対象
    }

    pub fn 変更(&self) -> &欄の変更<配置情報の欄> {
        &self.変更
    }

    /// @explain 対象の物へ、欄の変更を当てる世界のファイルのコマンドにする。対象が世界のファイルに無いか、欄の変更を当てられなければ理由を返す。
    pub fn try_into世界のファイルのコマンド(self, ファイル: &世界のファイル) -> Result<世界のファイルCommand, 配置情報のコマンドの生成Error> {
        self.対象.try_欄の変更からコマンドを作る(ファイル, self.変更)
    }
}
