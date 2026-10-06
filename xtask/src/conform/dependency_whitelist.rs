//! 依存白リスト検査: 各クレートのCargo.tomlが許可された依存だけを持つか確認する。
//! 依存追加は親の採用審査 + この表の更新が必要（意図的な二重台帳。Cargo.toml側の
//! 変更だけでは通らないことが検査の目的）。
//! ゲームの実行ファイルとエディターの両方が使う共有の層のクレートについては、その白リストが blitz_app の白リストに含まれることも検査する。

mod ledger;
#[path = "dependency_whitelist/共有の層の包含の検査.rs"]
mod 共有の層の包含の検査;

use std::path::{Path, PathBuf};

use super::cargo_toml_parse::{クレート名を取り出す, パッケージ宣言のファイル名, 依存名一覧を取り出す};
use super::error::規約検査の破れ;
use super::report::検査の報告;
use super::violation::違反;
use ledger::{共有の層, 台帳のファイル, 白リスト};

/// クレートが並ぶ置き場。ここを開いて対象のパッケージ宣言を集める。
pub(super) const クレートの置き場: &str = "crates";

/// ツールの唯一の入口が住む置き場。クレートの置き場の外にあるため、走査でなく名指しで足す。
const ツールの入口の置き場: &str = "xtask";

pub fn 全クレートを検査する() -> Result<Vec<違反>, 規約検査の破れ> {
    let mut 違反一覧 = Vec::new();
    for パス in パッケージ宣言のパス一覧を集める()? {
        let 内容 = std::fs::read_to_string(&パス).map_err(|誤り| 規約検査の破れ::ファイルを読めなかった(&パス, 誤り))?;
        違反一覧.extend(単一クレートを検査する(&パス, &内容));
    }
    Ok(違反一覧)
}

pub(super) fn パッケージ宣言のパス一覧を集める() -> Result<Vec<PathBuf>, 規約検査の破れ> {
    let 読めなかった = |誤り| 規約検査の破れ::検査対象のディレクトリを読めなかった {
        ディレクトリ: PathBuf::from(クレートの置き場),
        誤り,
    };
    let mut 対象一覧: Vec<PathBuf> = Vec::new();
    let 読み取り結果 = std::fs::read_dir(クレートの置き場).map_err(読めなかった)?;
    for エントリ結果 in 読み取り結果 {
        let エントリ = エントリ結果.map_err(読めなかった)?;
        let 候補 = エントリ.path().join(パッケージ宣言のファイル名);
        if 候補.is_file() {
            対象一覧.push(候補);
        }
    }
    対象一覧.push(Path::new(ツールの入口の置き場).join(パッケージ宣言のファイル名));

    Ok(対象一覧)
}

/// 台帳が共有の層と名指したクレートの白リストが、包むクレートの白リストに含まれるかを検査する。台帳の表だけを読み、ファイルを開かない。
pub fn 共有の層の包含を検査する() -> 検査の報告 {
    共有の層.白リストに照らして検査する(&白リスト, Path::new(台帳のファイル))
}

fn 単一クレートを検査する(パス: &Path, 内容: &str) -> Vec<違反> {
    let クレート名 = match クレート名を取り出す(内容) {
        Some(名前) => 名前,
        None => return vec![違反::ファイル単位(パス.to_path_buf(), "パッケージ名が読み取れない".to_string())],
    };
    let 依存名一覧 = 依存名一覧を取り出す(内容);
    match 白リスト.iter().find(|(名前, _)| *名前 == クレート名) {
        Some((_, 許可一覧)) => 依存名一覧
            .into_iter()
            .filter(|依存名| !許可一覧.contains(&依存名.as_str()))
            .map(|依存名| 違反::ファイル単位(パス.to_path_buf(), format!("白リスト外の依存: {依存名}")))
            .collect(),
        None => 依存名一覧.into_iter().map(|依存名| 違反::ファイル単位(パス.to_path_buf(), format!("白リスト未登録クレート({クレート名})の依存: {依存名}"))).collect(),
    }
}
