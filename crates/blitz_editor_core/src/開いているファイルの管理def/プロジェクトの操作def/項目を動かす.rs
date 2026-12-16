//! 改名・移動・確認済みの削除を、同じ一組の移動として扱う。

use super::一緒に動かすファイル::一緒に動かす;
use super::位置の検査::{ごみ箱の中の位置, 名前を確かめる, 種類を確かめる, 項目の位置};
use super::{プロジェクトの操作, プロジェクトの項目};
use crate::{自動保存ErrorList, 開いているファイルの管理};
use std::{io, path::Path};

impl 開いているファイルの管理 {
    /// 木の操作を行い、選び直す相対位置(削除なら無し)と自動保存の警告を返す。
    pub fn try_プロジェクトの操作を行う(&mut self, 操作: &プロジェクトの操作) -> io::Result<(Option<String>, 自動保存ErrorList)> {
        let (項目, 先) = match 操作 {
            プロジェクトの操作::フォルダーを作る(親) => return Ok((Some(self.空いた名前でフォルダーを作る(親.as_ref())?), 自動保存ErrorList::default())),
            プロジェクトの操作::名前を変える(項目, 名前) => (項目, Some(改名した表記(項目, 名前)?)),
            プロジェクトの操作::動かす(項目, 親) => {
                let 表記 = 項目.to斜線で区切った表記();
                let 名前 = 表記.rsplit_once('/').map_or(表記.as_str(), |(_, 名前)| 名前);
                (項目, Some(親.as_ref().map_or_else(|| 名前.to_owned(), |親| format!("{}/{名前}", 親.to斜線で区切った表記()))))
            }
            プロジェクトの操作::確認して消す(項目) => (項目, None),
        };
        let 元 = 項目.to斜線で区切った表記();
        let フォルダーか = matches!(項目, プロジェクトの項目::フォルダー(_));
        let 根 = self.操作の根();
        let 元の位置 = 項目の位置(根, &元)?;
        種類を確かめる(&元の位置, フォルダーか)?;
        if let Some(表記) = &先 {
            if 表記 == &元 {
                return Ok((先, 自動保存ErrorList::default()));
            }
            if Path::new(表記).starts_with(&元) {
                return Err(io::Error::other("フォルダーを自分自身の中に移動できません。"));
            }
            項目の位置(根, 表記)?;
            if !self.保存先として空いているか(表記)? {
                return Err(io::Error::other("移動先は既に保存先に使われています。"));
            }
        }
        let 準備 = self.保存先を動かす準備(&元, 先.as_deref())?;
        let 先の位置 = match &先 {
            Some(表記) => 根.join(表記),
            None => ごみ箱の中の位置(根, &元)?,
        };
        一緒に動かす(&元の位置, &先の位置, フォルダーか)?;
        let 警告 = self.保存先を動かす(準備)?;
        self.アセットの識別子で開く窓口.表を読み直す(&self.登録簿とプロジェクトフォルダー, &self.開いているファイルlist);
        Ok((先, 警告))
    }
}

fn 改名した表記(項目: &プロジェクトの項目, 名前: &str) -> io::Result<String> {
    名前を確かめる(名前)?;
    let 元 = 項目.to斜線で区切った表記();
    let (親, 元の名前) = 元.rsplit_once('/').unwrap_or(("", &元));
    let 新しい名前 = match (項目, 元の名前.rsplit_once('.')) {
        (プロジェクトの項目::ファイル(_), Some((_, 拡張子))) => format!("{名前}.{拡張子}"),
        _ => 名前.to_owned(),
    };
    Ok(if 親.is_empty() { 新しい名前 } else { format!("{親}/{新しい名前}") })
}
