//! プロジェクトフォルダーの下で見つけた自動保存の候補、復旧できない理由、保存済みのときの自動保存のファイルと、読めずに飛ばした項目の数を持つ。
//! 参照: `_doc/設計/モデル編集の保存と開く速さ/保存した後も自動保存を足し続ける実装の設計.md` の「判断3」。

use blitz_design::{MValueObject, M不変Data};

#[path = "自動保存の候補list/見つけた保存済みのときの自動保存のファイルdef.rs"]
pub(crate) mod 見つけた保存済みのときの自動保存のファイルdef;

use crate::自動保存Error;
use crate::自動保存の候補def::自動保存の候補;
use 見つけた保存済みのときの自動保存のファイルdef::見つけた保存済みのときの自動保存のファイル;

/// 自動保存の候補Listとは、復旧できる自動保存の候補、復旧できない理由、保存済みのときの自動保存のファイルと、検索で読めずに飛ばした項目の数をまとめた結果のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 自動保存の候補List {
    候補list: Vec<自動保存の候補>,
    戻せなかった失敗list: Vec<自動保存Error>,
    保存済みのときの自動保存のファイルlist: Vec<見つけた保存済みのときの自動保存のファイル>,
    読めずに飛ばした項目の数: usize,
}

impl M不変Data for 自動保存の候補List {}
impl MValueObject for 自動保存の候補List {}

impl 自動保存の候補List {
    pub(crate) fn new(
        候補list: Vec<自動保存の候補>, 戻せなかった失敗list: Vec<自動保存Error>, 保存済みのときの自動保存のファイルlist: Vec<見つけた保存済みのときの自動保存のファイル>, 読めずに飛ばした項目の数: usize
    ) -> Self {
        Self {
            候補list,
            戻せなかった失敗list,
            保存済みのときの自動保存のファイルlist,
            読めずに飛ばした項目の数,
        }
    }

    pub(crate) fn iter候補(&self) -> impl Iterator<Item = &自動保存の候補> {
        self.候補list.iter()
    }

    pub(crate) fn iter保存済みのときの自動保存のファイル(&self) -> impl Iterator<Item = &見つけた保存済みのときの自動保存のファイル> {
        self.保存済みのときの自動保存のファイルlist.iter()
    }

    /// 復旧の候補が無いか。
    pub fn 戻せるものが無いか(&self) -> bool {
        self.候補list.is_empty()
    }

    /// 見つけたが戻せないと分かったもの(元の保存先の拡張子に当たるファイルの種類が無い・元の保存先をプロジェクトフォルダーの下にできない・更新時刻を読めない)。自動保存のファイルは残す。
    pub fn 戻せなかったもの(&self) -> &[自動保存Error] {
        &self.戻せなかった失敗list
    }

    /// 読めずに飛ばしたディレクトリと、名前が自動保存のファイルなのに実体を確認できなかったファイルの数。自動保存と無関係な項目の読めなさは数えない。0 でなければ、見つかっていない自動保存のファイルがありうる。
    pub fn 読めずに飛ばした項目の数(&self) -> usize {
        self.読めずに飛ばした項目の数
    }

    /// 復旧の問いに並べる保存先と、保存先が後で書き換わっていればその説明。
    pub fn iter確認の文(&self) -> impl Iterator<Item = String> + '_ {
        self.候補list.iter().map(自動保存の候補::確認の文)
    }
}
