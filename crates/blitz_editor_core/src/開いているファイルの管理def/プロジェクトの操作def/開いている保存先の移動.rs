//! 動かす前に子孫のタブの保存先まで決める。実体は別名で開いたファイルや保存の予約との衝突に使う。

use crate::プロジェクトフォルダーの実体def::try_在る部分を正規化する;
use crate::実体の表記def::実体の表記;
use crate::{プロジェクトフォルダーの下の保存先, 確認済みの移った先, 自動保存ErrorList, 開いているファイルの管理, 開いている編集ファイルの識別子};
use std::{io, path::Path};

pub(super) struct 保存先の移動 {
    タブ: 開いている編集ファイルの識別子,
    移った先: 確認済みの移った先,
}

fn 実体(位置: &Path) -> io::Result<実体の表記> {
    Ok(実体の表記::from正規化したパス(&try_在る部分を正規化する(位置)?))
}

fn 使用中か(保存先: &プロジェクトフォルダーの下の保存先, 位置: &実体の表記, 表記: &str) -> bool {
    保存先.実体().下にあるか(位置) || 子孫の部分(&保存先.相対パス().to斜線で区切った表記(), 表記).is_some()
}

fn 子孫の部分<'表記>(位置: &'表記 str, 親: &str) -> Option<&'表記 str> {
    位置.strip_prefix(親).filter(|残り| 残り.is_empty() || 残り.starts_with('/'))
}

impl 開いているファイルの管理 {
    pub(super) fn 操作の根(&self) -> &Path {
        self.登録簿とプロジェクトフォルダー.プロジェクトフォルダー().ディレクトリ().外部の道具へ渡すパス()
    }

    pub(super) fn 保存先として空いているか(&self, 表記: &str) -> io::Result<bool> {
        let 先 = 実体(&self.操作の根().join(表記))?;
        Ok(!self
            .開いているファイルlist
            .iterファイル()
            .any(|ファイル| 使用中か(ファイル.保存先(), &先, 表記) || ファイル.予約した保存先list().iter().any(|予約| 使用中か(予約, &先, 表記))))
    }

    pub(super) fn 保存先を動かす準備(&self, 元: &str, 先: Option<&str>) -> io::Result<Vec<保存先の移動>> {
        let 元の実体 = 実体(&self.操作の根().join(元))?;
        let mut 列 = Vec::new();
        for ファイル in self.開いているファイルlist.iterファイル() {
            if ファイル.予約した保存先list().iter().any(|予約| 使用中か(予約, &元の実体, 元)) {
                return Err(io::Error::other("保存の予約があります。書き終えてからやり直してください。"));
            }
            let 保存先 = ファイル.保存先();
            if !使用中か(保存先, &元の実体, 元) {
                continue;
            }
            let 先 = 先.ok_or_else(|| io::Error::other("消す前に、この場所で開いているファイルを閉じてください。"))?;
            let 表記 = 保存先.相対パス().to斜線で区切った表記();
            let 残り = 子孫の部分(&表記, 元)
                .filter(|_| 保存先.実体().下にあるか(&元の実体))
                .ok_or_else(|| io::Error::other("別の位置から開いているファイルがあります。閉じてからやり直してください。"))?;
            if !ファイル.移動の前に保存を揃えられたか() {
                return Err(io::Error::other("保存中のファイルがあります。書き終えてからやり直してください。"));
            }
            let 新しい保存先 = self
                .登録簿とプロジェクトフォルダー
                .try_toプロジェクトフォルダーの下の保存先(ファイル.種類の名前(), &format!("{先}{残り}"))
                .map_err(io::Error::other)?;
            列.push(保存先の移動 {
                タブ: ファイル.識別子(),
                移った先: 確認済みの移った先::from確認済みの保存先(新しい保存先),
            });
        }
        Ok(列)
    }

    pub(super) fn 保存先を動かす(&mut self, 列: Vec<保存先の移動>) -> io::Result<自動保存ErrorList> {
        let mut 警告 = 自動保存ErrorList::default();
        for 保存先の移動 { タブ, 移った先 } in 列 {
            // 準備とここは同じ一つの操作で、タブの閉鎖も明示の保存の依頼も挟まない。
            let ファイル = self.findファイルmut(タブ).ok_or_else(|| io::Error::other("移動したファイルのタブがありません。"))?;
            警告 = 警告.with失敗の列を足した(ファイル.try_set外で移った保存先(移った先).map_err(io::Error::other)?);
            ファイル.外の様子を調べる();
        }
        Ok(警告)
    }
}
