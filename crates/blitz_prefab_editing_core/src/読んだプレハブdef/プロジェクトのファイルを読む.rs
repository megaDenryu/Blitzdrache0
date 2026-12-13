//! 保存先のパスを鍵に、編集中の値をディスクより先に採る。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use blitz_editor_core::{プロジェクトフォルダー, 保存できるファイル, 保存先, 開いているファイルList};
use blitz_model_editing_core::骨格のファイル;

use super::プロジェクトのファイルを探す::readファイルのパスlist;
use super::{プレハブを読む途中の失敗, 読んだプレハブ};
use crate::プレハブ;

pub(super) fn readプロジェクトと開いているファイル(
    プロジェクト: &プロジェクトフォルダー, 開いているファイルlist: Option<&開いているファイルList>,
) -> 読んだプレハブ {
    let mut 読んだ値 = 読んだプレハブ::default();
    let プレハブの拡張子 = プレハブ::保存先の拡張子.点を除いた表記();
    let 骨格の拡張子 = 骨格のファイル::保存先の拡張子.点を除いた表記();
    let ディスクのパスlist = readファイルのパスlist(
        プロジェクト.ディレクトリ().外部の道具へ渡すパス(),
        |パス| 同じ拡張子か(パス, &プレハブの拡張子) || 同じ拡張子か(パス, &骨格の拡張子),
        &mut 読んだ値.読み込みの失敗list,
    );
    let mut 読むパスmap: BTreeMap<_, _> = ディスクのパスlist.iter().map(|パス| (パス.as_path(), None)).collect();
    if let Some(開いているファイルlist) = 開いているファイルlist {
        for 編集ファイル in 開いているファイルlist.iterファイル().filter(|ファイル| {
            ファイル.as型付きの開いている編集ファイル::<プレハブ>().is_some() || ファイル.as型付きの開いている編集ファイル::<骨格のファイル>().is_some()
        }) {
            let 保存先 = 編集ファイル.保存先().保存先().ファイル().外部の道具へ渡すパス();
            let パス = ディスクの同じファイルを探す(保存先, &ディスクのパスlist).unwrap_or(保存先);
            読むパスmap.insert(パス, Some(編集ファイル));
        }
    }
    for (パス, 編集ファイル) in 読むパスmap {
        if let Some(編集ファイル) = 編集ファイル {
            if let Some(プレハブ) = 編集ファイル.as型付きの開いている編集ファイル::<プレハブ>() {
                読んだ値.プレハブlist.push(プレハブ.ファイル().clone());
            } else if let Some(骨格) = 編集ファイル.as型付きの開いている編集ファイル::<骨格のファイル>() {
                読んだ値.骨格のファイルlist.push(骨格.ファイル().clone());
            }
            continue;
        }
        let 読み込み = if 同じ拡張子か(パス, &プレハブの拡張子) {
            try_readファイル(パス).map(|プレハブ| 読んだ値.プレハブlist.push(プレハブ))
        } else {
            try_readファイル(パス).map(|骨格| 読んだ値.骨格のファイルlist.push(骨格))
        };
        if let Err(失敗) = 読み込み {
            読んだ値.読み込みの失敗list.push(失敗);
        }
    }
    読んだ値.読み込みの失敗list.sort_by(|左, 右| 左.パス().cmp(右.パス()));
    読んだ値
}

fn ディスクの同じファイルを探す<'パス>(保存先: &Path, ディスクのパスlist: &'パス [PathBuf]) -> Option<&'パス Path> {
    if let Ok(位置) = ディスクのパスlist.binary_search_by(|パス| パス.as_path().cmp(保存先)) {
        return ディスクのパスlist.get(位置).map(PathBuf::as_path);
    }
    // 表記が異なる保存先は実体で照合する。保存前のファイルは追加で読む対象として残す。
    let 実体 = 保存先.canonicalize().ok()?;
    ディスクのパスlist.iter().map(PathBuf::as_path).find(|パス| パス.canonicalize().is_ok_and(|ディスクの実体| ディスクの実体 == 実体))
}

fn 同じ拡張子か(パス: &Path, 拡張子: &str) -> bool {
    パス.extension().is_some_and(|末尾| 末尾.eq_ignore_ascii_case(拡張子))
}

fn try_readファイル<ファイル: 保存できるファイル>(パス: &Path) -> Result<ファイル, プレハブを読む途中の失敗> {
    let 保存先 = 保存先::try_fromダイアログで選ばれたもの(パス.to_path_buf()).map_err(|理由| プレハブを読む途中の失敗::new(パス.to_path_buf(), 理由))?;
    let 内容 = 保存先.try_read保存の内容().map_err(|理由| プレハブを読む途中の失敗::new(パス.to_path_buf(), 理由))?;
    ファイル::try_from保存の内容(&内容).map_err(|理由| プレハブを読む途中の失敗::new(パス.to_path_buf(), 理由))
}
