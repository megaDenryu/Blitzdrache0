//! 置き場の適用と排他の保持。初期の拒否は、層6が起動を続けられるか判断するために保持する。
use crate::使用中のプロジェクト置き場def::使用中のプロジェクト置き場;
use crate::{プロジェクト置き場, プロジェクト置き場の書き換えError, 自動保存の使い方};

pub(crate) struct 置き場の受け付け {
    今の置き場: Option<使用中のプロジェクト置き場>,
    起動時の失敗: Option<プロジェクト置き場の書き換えError>,
}
impl 置き場の受け付け {
    pub(crate) fn new(置き場: Option<プロジェクト置き場>, 使い方: 自動保存の使い方) -> Self {
        let mut 受け付け = Self {
            今の置き場: None, 起動時の失敗: None
        };
        受け付け.起動時の失敗 = 受け付け.try_set置き場(置き場, 使い方).err();
        受け付け
    }
    pub(crate) fn 起動時の結果(&self) -> Result<(), プロジェクト置き場の書き換えError> {
        self.起動時の失敗.clone().map_or(Ok(()), Err)
    }
    pub(crate) fn 置き場(&self) -> Option<&プロジェクト置き場> {
        self.今の置き場.as_ref().map(使用中のプロジェクト置き場::置き場)
    }
    pub(crate) fn try_set置き場(&mut self, 置き場: Option<プロジェクト置き場>, 使い方: 自動保存の使い方) -> Result<(), プロジェクト置き場の書き換えError> {
        if let (Some(今), Some(新しい)) = (&mut self.今の置き場, &置き場) {
            if 今.同じ実体か(新しい).map_err(|失敗| プロジェクト置き場の書き換えError::ロックの入出力 { 説明: 失敗.to_string() })? {
                今.置き場の表記を替える(新しい.clone());
                self.起動時の失敗 = None;
                return Ok(());
            }
        }
        let 新しい = 置き場.map(|置き場| 使用中のプロジェクト置き場::try_new(置き場, 使い方)).transpose()?;
        let 古い = std::mem::replace(&mut self.今の置き場, 新しい);
        drop(古い);
        self.起動時の失敗 = None;
        Ok(())
    }
}
