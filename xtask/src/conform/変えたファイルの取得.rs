//! @explain @purpose @external 変えたファイルの取得とは、git の参照から先端までのコミットで足された・変わった・名前を変えたファイルを、リポジトリのルートからの相対の表記で集める手順のことである。
//! 日本語のパスが引用符で囲まれないよう、名前を NUL 区切りで受ける(`-z`)。消えたファイルは集めない(`--diff-filter=AMR`)。三点の指定(`<参照>...HEAD`)は、参照と先端の分かれた元から先端までの変更を指す。

use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use super::error::規約検査Error;
use super::走査した原文の一覧::斜線で揃えたパス;
use crate::リポジトリのパス::リポジトリの中のパス;

pub(super) fn try_変えたファイルを集める(リポジトリ: &リポジトリの中のパス, 参照: &str) -> Result<HashSet<斜線で揃えたパス>, 規約検査Error> {
    // @purpose @external 参照が `-` で始まると git の選択肢として読まれるため、参照として受けない。
    if 参照.starts_with('-') {
        return Err(規約検査Error::変えたファイルをgitから得られなかった {
            参照: 参照.to_string(),
            理由: "参照が - で始まっている".to_string(),
        });
    }
    let 出力 = Command::new("git")
        .args(["diff", "--name-only", "-z", "--diff-filter=AMR"])
        .arg(format!("{参照}...HEAD"))
        .current_dir(リポジトリ.このディレクトリ().外部の道具へ渡すパス())
        .output()
        .map_err(|誤り| 規約検査Error::変えたファイルをgitから得られなかった {
            参照: 参照.to_string(),
            理由: 誤り.to_string(),
        })?;
    if !出力.status.success() {
        return Err(規約検査Error::変えたファイルをgitから得られなかった {
            参照: 参照.to_string(),
            理由: String::from_utf8_lossy(&出力.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&出力.stdout).split('\0').filter(|行| !行.is_empty()).map(|行| 斜線で揃えたパス::fromパス(Path::new(行))).collect())
}
