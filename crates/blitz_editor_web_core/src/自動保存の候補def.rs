//! 置き場の下で見つけた、戻せる自動保存のファイル1つ。元の編集ファイルの保存先と、それを開く道具の組であり、自動保存のファイルの場所は保存先から決まる。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::保存の内容;

use crate::自動保存と保存先def::自動保存と保存先;
use crate::{置き場の下の保存先, 自動保存の失敗, 道具の種類の名前};

// 戻せる自動保存のファイルの、元の保存先と、それを開く道具の種類の名前の組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 自動保存の候補 {
    道具の種類の名前: 道具の種類の名前,
    保存先: 自動保存と保存先,
    保存先のほうが新しいか: bool,
}

impl M不変Data for 自動保存の候補 {}
impl MValueObject for 自動保存の候補 {}

impl 自動保存の候補 {
    pub(crate) fn try_new(道具の種類の名前: 道具の種類の名前, 保存先: 置き場の下の保存先) -> Result<Self, 自動保存の失敗> {
        let 保存先 = 自動保存と保存先::new(保存先);
        let 保存先のほうが新しいか = 保存先.try_保存先のほうが新しいか().map_err(|失敗| 自動保存の失敗::戻せなかった(保存先.表記().clone(), 失敗))?;
        Ok(Self {
            道具の種類の名前,
            保存先,
            保存先のほうが新しいか,
        })
    }

    pub(crate) fn 道具の種類の名前(&self) -> &道具の種類の名前 {
        &self.道具の種類の名前
    }

    // 元の編集ファイルの保存先。
    pub(crate) fn 保存先(&self) -> &置き場の下の保存先 {
        self.保存先.保存先()
    }

    // 自動保存のファイルの中身(保存の形)を読む。
    pub(crate) fn try_自動保存のファイルを読む(&self) -> Result<保存の内容, 自動保存の失敗> {
        self.保存先.自動保存先().try_読む().map_err(|失敗| 自動保存の失敗::戻せなかった(self.保存先.表記().clone(), 失敗))
    }

    pub(crate) fn 場所の組(&self) -> &自動保存と保存先 {
        &self.保存先
    }
    pub(crate) fn 確認の文(&self) -> String {
        if self.保存先のほうが新しいか {
            format!("{} (保存先のほうが新しい。保存先は自動保存の後に書き換わっている)", self.保存先.表記())
        } else {
            self.保存先.表記().to_string()
        }
    }
}
