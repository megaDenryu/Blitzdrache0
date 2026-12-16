//! 木の表示用の位置を、操作の直前にプロジェクトの中の位置として調べ直す。

use crate::{プロジェクトフォルダーの直下の項目, 自動保存のファイルdef::自動保存のファイル};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn 名前を確かめる(名前: &str) -> io::Result<()> {
    let 前半 = 名前.split_once('.').map_or(名前, |(前半, _)| 前半).trim_end().to_ascii_uppercase();
    let 予約名か = matches!(前半.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || 前半
            .strip_prefix("COM")
            .or_else(|| 前半.strip_prefix("LPT"))
            .is_some_and(|番号| matches!(番号, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"));
    if 名前.is_empty() || 名前.starts_with('.') || 名前.ends_with([' ', '.']) || 名前.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) || 名前.contains(char::is_control) || 予約名か {
        return Err(io::Error::other("使えない名前です。区切り・先頭の点・末尾の空白や点・予約名などは使えません。"));
    }
    Ok(())
}

pub(super) fn 項目の位置(根: &Path, 表記: &str) -> io::Result<PathBuf> {
    let (親, 名前) = 表記.rsplit_once('/').unwrap_or(("", 表記));
    名前を確かめる(名前)?;
    if 表記.eq_ignore_ascii_case(プロジェクトフォルダーの直下の項目::目印.名前())
        || 名前
            .rsplit_once('.')
            .is_some_and(|(_, 拡張子)| 拡張子.eq_ignore_ascii_case("meta") || 自動保存のファイル::拡張子.大文字と小文字を区別せず表記と同じか(拡張子))
    {
        return Err(io::Error::other("プロジェクトの目印・メタファイル・自動保存は直接操作できません。"));
    }
    let mut 位置 = 根.to_owned();
    if !親.is_empty() {
        for 成分 in 親.split('/') {
            名前を確かめる(成分)?;
            位置.push(成分);
            種類を確かめる(&位置, true)?;
        }
    }
    Ok(位置.join(名前))
}

pub(super) fn 種類を確かめる(位置: &Path, フォルダーか: bool) -> io::Result<()> {
    let 属性 = fs::symlink_metadata(位置)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const 再解析ポイント: u32 = 0x400;
        if 属性.file_attributes() & 再解析ポイント != 0 {
            return Err(io::Error::other("リンクは操作できません。"));
        }
    }
    if !(if フォルダーか { 属性.is_dir() } else { 属性.is_file() }) {
        return Err(io::Error::other("リンク、または種類の変わった項目は操作できません。"));
    }
    Ok(())
}

// 壊れたリンクを空きとみなさず、読み取り失敗も握り潰さない。
pub(super) fn 空いているか(位置: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(位置) {
        Ok(_) => Ok(false),
        Err(理由) if 理由.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(理由) => Err(理由),
    }
}

pub(super) fn 番号別の置き場(親: &Path, 接頭辞: &str) -> io::Result<PathBuf> {
    for 番号 in 1..=u32::MAX {
        let 位置 = 親.join(format!("{接頭辞}{番号}"));
        match fs::create_dir(&位置) {
            Ok(()) => return Ok(位置),
            Err(理由) if 理由.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(理由) => return Err(理由),
        }
    }
    Err(io::Error::other("空いた番号がありません。"))
}

pub(super) fn ごみ箱の中の位置(根: &Path, 表記: &str) -> io::Result<PathBuf> {
    let mut 親 = 根.to_owned();
    for 名前 in [プロジェクトフォルダーの直下の項目::作業フォルダー.名前(), "ごみ箱"] {
        親.push(名前);
        if 空いているか(&親)? {
            fs::create_dir(&親)?;
        }
        種類を確かめる(&親, true)?;
    }
    let mut 置き場 = 番号別の置き場(&親, "")?;
    if let Some((元の親, _)) = 表記.rsplit_once('/') {
        for 成分 in 元の親.split('/') {
            置き場.push(成分);
            fs::create_dir(&置き場)?;
        }
    }
    Ok(置き場.join(表記.rsplit_once('/').map_or(表記, |(_, 名前)| 名前)))
}
