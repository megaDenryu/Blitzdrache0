//! @explain 自動保存のファイルが復旧の候補になる名前か、保存済み用の名前かを表す値。

use blitz_design::{MValueObject, M不変Data};

use super::自動保存のファイル;
use crate::{プロジェクトフォルダーからの相対パス, 保存先};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum 自動保存の名前 {
    復旧の候補,
    保存済み用,
}

impl M不変Data for 自動保存の名前 {}
impl MValueObject for 自動保存の名前 {}

impl 自動保存の名前 {
    /// @explain 元のファイル1つに付きうる自動保存の名前の全部。元のファイルを動かすとき、横の自動保存を一緒に動かすために回す。
    pub(crate) const 全部: [Self; 2] = [Self::復旧の候補, Self::保存済み用];

    pub(crate) fn calc場所(self, 元の保存先: &保存先) -> 保存先 {
        let 元のファイル = 元の保存先.ファイル();
        let 拡張子 = 自動保存のファイル::拡張子.パスの基盤の拡張子();
        let ファイル = match self {
            Self::復旧の候補 => 元のファイル.拡張子を足したファイル(拡張子),
            Self::保存済み用 => 元のファイル.拡張子を足したファイル(自動保存のファイル::保存済み用の拡張子.パスの基盤の拡張子()).拡張子を足したファイル(拡張子),
        };
        保存先::new(ファイル)
    }

    // @explain 保存済み用の名前なら、元の保存先の表記を返す。
    pub(crate) fn calc元の保存先の表記(相対パス: &プロジェクトフォルダーからの相対パス) -> Option<String> {
        let 表記 = 相対パス.to斜線で区切った表記();
        let 末尾 = format!(".{}.{}", 自動保存のファイル::保存済み用の拡張子, 自動保存のファイル::拡張子);
        // @explain 「.blitzsaved」だけのファイル名は拡張子を持たない。
        表記.strip_suffix(&末尾).filter(|元| !元.is_empty() && !元.ends_with('/')).map(str::to_owned)
    }

    // @explain 復旧の候補の名前なら、自動保存の拡張子を除いた元の保存先の表記を返す。保存済み用の名前と、自動保存の拡張子で終わらない名前は無い。`calc元の保存先の表記` と対であり、見せる中身と復旧が、自動保存のファイルの名前をこの2つで読み解く。
    pub(crate) fn calc復旧の候補の元の保存先の表記(相対パス: &プロジェクトフォルダーからの相対パス) -> Option<String> {
        if Self::calc元の保存先の表記(相対パス).is_some() {
            return None;
        }
        相対パス.to斜線で区切った表記().strip_suffix(&format!(".{}", 自動保存のファイル::拡張子)).map(str::to_owned)
    }
}
