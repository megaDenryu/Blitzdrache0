//! プロジェクトの下の編集ファイルを探し、探せなかった場所と理由を控える。

use std::fs;
use std::path::{Path, PathBuf};

use blitz_editor_core::プロジェクトフォルダー;

use super::プレハブを読む途中の失敗;

pub(super) fn readファイルのパスlist(
    ルート: &Path, 対象か: impl Fn(&Path) -> bool, 失敗list: &mut Vec<プレハブを読む途中の失敗>,
) -> Vec<PathBuf> {
    let 実体 = match ルート.canonicalize() {
        Ok(実体) => 実体,
        Err(理由) => {
            失敗list.push(プレハブを読む途中の失敗::new(ルート.to_path_buf(), 理由));
            return Vec::new();
        }
    };
    let mut ファイルlist = Vec::new();
    let mut フォルダーlist = vec![ルート.to_path_buf()];
    while let Some(フォルダー) = フォルダーlist.pop() {
        let 項目list = match fs::read_dir(&フォルダー) {
            Ok(項目list) => 項目list,
            Err(理由) => {
                失敗list.push(プレハブを読む途中の失敗::new(フォルダー, 理由));
                continue;
            }
        };
        for 項目 in 項目list {
            let 項目 = match 項目 {
                Ok(項目) => 項目,
                Err(理由) => {
                    失敗list.push(プレハブを読む途中の失敗::new(フォルダー.clone(), 理由));
                    continue;
                }
            };
            let パス = 項目.path();
            match 項目.file_type() {
                Ok(種類) if 種類.is_dir() => {
                    if !たどらないフォルダーか(&パス) {
                        フォルダーlist.push(パス);
                    }
                }
                Ok(種類) if 対象か(&パス) => {
                    if 種類.is_file() {
                        ファイルlist.push(パス);
                    } else if 種類.is_symlink() {
                        match パス.canonicalize() {
                            Ok(行き先) if 行き先.starts_with(&実体) && 行き先.is_file() => ファイルlist.push(パス),
                            Ok(_) => 失敗list.push(プレハブを読む途中の失敗::new(パス, "リンクの行き先がプロジェクト内のファイルではない")),
                            Err(理由) => 失敗list.push(プレハブを読む途中の失敗::new(パス, 理由)),
                        }
                    } else {
                        失敗list.push(プレハブを読む途中の失敗::new(パス, "通常のファイルとして読めない"));
                    }
                }
                Ok(_) => {}
                Err(理由) => 失敗list.push(プレハブを読む途中の失敗::new(パス, 理由)),
            }
        }
    }
    ファイルlist.sort();
    ファイルlist
}

fn たどらないフォルダーか(パス: &Path) -> bool {
    [プロジェクトフォルダー::版管理のフォルダーの名前, プロジェクトフォルダー::エディターの作業フォルダーの名前]
        .iter()
        .any(|名前| パス.file_name().is_some_and(|項目名| 項目名.eq_ignore_ascii_case(名前.to_string().as_str())))
}
