//! プロジェクトフォルダーの下で見つけた、戻せる自動保存のファイル1つ。元のファイルの保存先と、それを開くファイルの種類と、保存先と自動保存の更新順の組であり、自動保存のファイルの場所は保存先から決まる。

use crate::自動保存のファイルdef::保存先と自動保存の更新順def::保存先と自動保存の更新順;
use crate::自動保存のファイルdef::自動保存と保存先def::自動保存と保存先;
use crate::{ファイルの種類の名前, プロジェクトフォルダーの下の保存先, 保存の内容, 自動保存Error};
use blitz_design::{MValueObject, M不変Data};

// 戻せる自動保存のファイルの、保存先の組とファイルの種類の名前と更新順。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 自動保存の候補 {
    種類の名前: ファイルの種類の名前,
    保存先: 自動保存と保存先,
    更新順: 保存先と自動保存の更新順,
}

impl M不変Data for 自動保存の候補 {}
impl MValueObject for 自動保存の候補 {}

impl 自動保存の候補 {
    pub(crate) fn try_new(種類の名前: ファイルの種類の名前, 保存先: プロジェクトフォルダーの下の保存先) -> Result<Self, 自動保存Error> {
        let 保存先 = 自動保存と保存先::new(保存先);
        let 更新順 = 保存先.try_更新順().map_err(|失敗| 自動保存Error::from復元失敗(保存先.相対パス().clone(), 失敗))?;
        Ok(Self { 種類の名前, 保存先, 更新順 })
    }

    pub(crate) fn 種類の名前(&self) -> &ファイルの種類の名前 {
        &self.種類の名前
    }

    // 元のファイルの保存先。
    pub(crate) fn 保存先(&self) -> &プロジェクトフォルダーの下の保存先 {
        self.保存先.保存先()
    }

    // 自動保存のファイルの中身(保存の形)を読む。
    pub(crate) fn try_自動保存のファイルを読む(&self) -> Result<保存の内容, 自動保存Error> {
        self.保存先.自動保存先().try_読む().map_err(|失敗| 自動保存Error::from復元失敗(self.保存先.相対パス().clone(), 失敗))
    }

    pub(crate) fn 場所の組(&self) -> &自動保存と保存先 {
        &self.保存先
    }
    pub(crate) fn 確認の文(&self) -> String {
        match self.更新順 {
            保存先と自動保存の更新順::保存先のほうが新しい => format!("{} (保存先のほうが新しい。保存先は自動保存の後に書き換わっている)", self.保存先.相対パス()),
            保存先と自動保存の更新順::保存先が新しくない => self.保存先.相対パス().to_string(),
        }
    }
}
