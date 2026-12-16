//! 本体を最後に動かす。メタファイルは中身を解釈せず、フォルダーの横にあっても組に含める。

use super::位置の検査::{種類を確かめる, 空いているか};
use super::{プロジェクトの操作Error, 操作Result};
use crate::自動保存のファイルdef::自動保存のファイル;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

fn 横のファイル(位置: &Path, フォルダーか: bool) -> Vec<PathBuf> {
    let mut 列 = vec![位置.with_added_extension("meta")];
    if !フォルダーか {
        let 拡張子 = 自動保存のファイル::拡張子.点を除いた表記();
        列.push(位置.with_added_extension(&拡張子));
        列.push(位置.with_added_extension(自動保存のファイル::保存済み用の拡張子.点を除いた表記()).with_added_extension(拡張子));
    }
    列
}

pub(super) fn 横も空いているか(位置: &Path, フォルダーか: bool) -> io::Result<bool> {
    for 候補 in 横のファイル(位置, フォルダーか) {
        if !空いているか(&候補)? {
            return Ok(false);
        }
    }
    空いているか(位置)
}

pub(super) fn 一緒に動かす(元: &Path, 先: &Path, フォルダーか: bool) -> 操作Result<()> {
    if !横も空いているか(先, フォルダーか)? {
        return Err(プロジェクトの操作Error::名前の重なり);
    }
    let mut 組 = Vec::new();
    for (前, 後) in 横のファイル(元, フォルダーか).into_iter().zip(横のファイル(先, フォルダーか)) {
        if !空いているか(&前)? {
            種類を確かめる(&前, false)?;
            組.push((前, 後, false));
        }
    }
    組.push((元.to_owned(), 先.to_owned(), フォルダーか));
    for (順番, (前, 後, フォルダー)) in 組.iter().enumerate() {
        if let Err(失敗) = 一つ動かす(前, 後, *フォルダー) {
            let mut 戻せなかった = false;
            let mut 説明 = format!("{} を {} に動かせません: {失敗}", 前.display(), 後.display());
            for (戻す先, 戻す元, _) in 組[..順番].iter().rev() {
                if let Err(理由) = 一つ動かす(戻す元, 戻す先, false) {
                    戻せなかった = true;
                    説明.push_str(&format!("。{} を {} に戻せません: {理由}", 戻す元.display(), 戻す先.display()));
                }
            }
            if 戻せなかった {
                return Err(プロジェクトの操作Error::戻せなかった(説明));
            }
            return Err(io::Error::new(失敗.kind(), 説明).into());
        }
    }
    Ok(())
}

// 本体と、在る横のファイルを、1回の頼みで OS のごみ箱へ送る。送れなければ何も消さずに失敗を返す。
pub(super) fn ごみ箱へ送る(元: &Path, フォルダーか: bool) -> 操作Result<()> {
    let mut 送るもの = Vec::new();
    for 横 in 横のファイル(元, フォルダーか) {
        if !空いているか(&横)? {
            種類を確かめる(&横, false)?;
            送るもの.push(横);
        }
    }
    送るもの.push(元.to_owned());
    trash::delete_all(&送るもの).map_err(プロジェクトの操作Error::ごみ箱へ送れない)
}

fn 一つ動かす(元: &Path, 先: &Path, フォルダーか: bool) -> io::Result<()> {
    if フォルダーか {
        if !空いているか(先)? {
            return Err(io::Error::other("移動先が既にあります。"));
        }
        return fs::rename(元, 先);
    }
    // rename は同名のファイルを上書きし得る。先に同じファイルに新しい名前を付けてから元の名前を外す。
    fs::hard_link(元, 先)?;
    if let Err(失敗) = fs::remove_file(元) {
        fs::remove_file(先).map_err(|理由| io::Error::other(format!("{失敗}。追加した名前も外せません: {理由}")))?;
        return Err(失敗);
    }
    Ok(())
}
