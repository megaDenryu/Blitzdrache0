//! 作る場所は選ばれた行から一度だけ決める。既存の本体・横のファイル・予約先のどれも使わない。

use super::一緒に動かすファイル::横も空いているか;
use super::位置の検査::{名前を確かめる, 番号別の置き場, 項目の位置};
use super::{プロジェクトの操作Error, 操作Result};
use crate::組んだ保存の内容def::組んだ保存の内容;
use crate::{ファイルの種類の名前, プロジェクトフォルダーの下の保存先, プロジェクトフォルダーの中のフォルダーの位置, 保存先, 開いているファイルの管理};
use std::{fs, io, path::Path};

impl 開いているファイルの管理 {
    /// タブを置き換える前に初めの内容を書く。返した場所を通常の「開く」に渡す。
    pub fn try_空いた名前でファイルを作る(
        &self, 種類の名前: &ファイルの種類の名前, 親: Option<&プロジェクトフォルダーの中のフォルダーの位置>, 初めの名前: &str
    ) -> 操作Result<プロジェクトフォルダーの下の保存先> {
        let 登録簿 = &self.登録簿とプロジェクトフォルダー;
        let 種類 = 登録簿.find種類(種類の名前).ok_or(プロジェクトの操作Error::未登録の種類)?;
        let 表記 = self.空いた名前(親, 初めの名前, &format!(".{}", 種類.拡張子()))?;
        let 保存先 = 登録簿.try_toプロジェクトフォルダーの下の保存先(種類の名前, &表記).map_err(io::Error::other)?;
        let 位置 = 保存先.保存先().ファイル().外部の道具へ渡すパス();
        新しいファイルだけを書く(位置, &種類.新しいファイルの内容())?;
        Ok(保存先)
    }

    pub(super) fn 空いた名前でフォルダーを作る(&self, 親: Option<&プロジェクトフォルダーの中のフォルダーの位置>) -> 操作Result<String> {
        let 表記 = self.空いた名前(親, "新しいフォルダー", "")?;
        fs::create_dir(self.操作の根().join(&表記))?;
        Ok(表記)
    }

    fn 空いた名前(&self, 親: Option<&プロジェクトフォルダーの中のフォルダーの位置>, 初めの名前: &str, 末尾: &str) -> 操作Result<String> {
        名前を確かめる(初めの名前)?;
        let 前 = 親.map_or_else(String::new, |親| format!("{}/", 親.to斜線で区切った表記()));
        for 番号 in 0..=u32::MAX {
            let 区別 = if 番号 == 0 { String::new() } else { format!(" {番号}") };
            let 表記 = format!("{前}{初めの名前}{区別}{末尾}");
            let 位置 = 項目の位置(self.操作の根(), &表記)?;
            if 横も空いているか(&位置, 末尾.is_empty())? && self.保存先として空いているか(&表記)? {
                return Ok(表記);
            }
        }
        Err(プロジェクトの操作Error::名前の重なり)
    }
}

// 通常の保存は既存ファイルを置き換えられるので、専用の一時フォルダーに書き、完成したものにだけ名前を付ける。
fn 新しいファイルだけを書く(位置: &Path, 内容: &組んだ保存の内容) -> io::Result<()> {
    let 親 = 位置.parent().ok_or_else(|| io::Error::other("親フォルダーがありません。"))?;
    let 一時 = 番号別の置き場(親, ".新規作成")?;
    let 下書き = 一時.join("内容");
    let 結果 = (|| {
        let 仮の保存先 = 保存先::try_fromダイアログで選ばれたもの(下書き.clone()).map_err(io::Error::other)?;
        仮の保存先.try_write組んだ保存の内容(内容, None).map_err(io::Error::other)?;
        fs::hard_link(&下書き, 位置)
    })();
    if let Err(失敗) = fs::remove_file(&下書き)
        && 失敗.kind() != io::ErrorKind::NotFound
    {
        log::warn!("新規作成の一時ファイルを消せません: {}: {失敗}", 下書き.display());
    }
    if let Err(失敗) = fs::remove_dir(&一時) {
        log::warn!("新規作成の一時フォルダーを消せません: {}: {失敗}", 一時.display());
    }
    結果
}
