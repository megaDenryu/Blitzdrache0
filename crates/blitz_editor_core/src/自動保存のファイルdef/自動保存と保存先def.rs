//! 元の保存先と、対応する自動保存の場所を揃えて運ぶ値。
use super::保存先と自動保存の更新順def::保存先と自動保存の更新順;
use crate::自動保存のファイルdef::自動保存のファイル;
use crate::{保存先, プロジェクトフォルダーからの相対パス, プロジェクトフォルダーの下の保存先};
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 自動保存と保存先 {
    保存先: プロジェクトフォルダーの下の保存先,
    自動保存先: 保存先,
}
impl M不変Data for 自動保存と保存先 {}
impl MValueObject for 自動保存と保存先 {}
impl 自動保存と保存先 {
    pub(crate) fn new(保存先: プロジェクトフォルダーの下の保存先) -> Self {
        Self {
            自動保存先: 自動保存のファイル::場所(保存先.保存先()),
            保存先,
        }
    }
    pub(crate) fn 保存先(&self) -> &プロジェクトフォルダーの下の保存先 {
        &self.保存先
    }
    pub(crate) fn 自動保存先(&self) -> &保存先 {
        &self.自動保存先
    }
    // 元の保存先の、プロジェクトフォルダーからの相対パス。失敗の文と復旧の問いに書く。
    pub(crate) fn 相対パス(&self) -> &プロジェクトフォルダーからの相対パス {
        self.保存先.相対パス()
    }
    pub(crate) fn try_更新順(&self) -> std::io::Result<保存先と自動保存の更新順> {
        let 元 = match self.保存先.保存先().ファイル().try_大きさと最終更新時刻を読む() {
            Ok(属性) => 属性,
            Err(失敗) if 失敗.kind() == std::io::ErrorKind::NotFound => return Ok(保存先と自動保存の更新順::保存先が新しくない),
            Err(失敗) => return Err(失敗),
        };
        let 自動 = self.自動保存先.ファイル().try_大きさと最終更新時刻を読む()?;
        Ok(if 元.最終更新時刻() > 自動.最終更新時刻() {
            保存先と自動保存の更新順::保存先のほうが新しい
        } else {
            保存先と自動保存の更新順::保存先が新しくない
        })
    }
}
