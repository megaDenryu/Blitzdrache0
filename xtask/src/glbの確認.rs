//! glTF入力契約の検査の入口。実体はアセットコンパイラの検査器exampleであり、ここが担当するのは引数の受け渡しと
//! 終了コードの写しだけである。起こし方は`アセット生成器`の器が持つ。
//! 参照: `.claude/規約/ツールとドキュメントの配置.md` の「ツールとドキュメントの配置」(xtaskはツールの唯一の入口)。

use std::process::ExitCode;

use blitz_asset_compiler::検査する契約;

use crate::アセット生成器::{アセット生成器の起動, 検査するファイルList, 生成の指定, 生成器の起動Error};

pub fn gltf入力契約を検査する(引数一覧: &[String]) -> ExitCode {
    match try_検査器を走らせる(引数一覧) {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            eprintln!("[xtask] glb契約検査が不合格または失敗である: {理由}");
            eprintln!("使い方: cargo xtask check-glb [--archetype|--part] <検査するglbまたはgltfのパス> ...");
            ExitCode::FAILURE
        }
    }
}

/// 契約を選ぶ文字列は全パスへ同じに効く。パスごとに契約を変えられる形にすると、検査していない契約のファイルが並びの中に紛れる。
fn try_検査器を走らせる(引数一覧: &[String]) -> Result<(), 生成器の起動Error> {
    let (契約, パス一覧) = 検査する契約::引数一覧から取り出す(引数一覧);
    アセット生成器の起動::try_始める(&生成の指定::入力するglTFの契約を検査する {
        検査する契約: 契約,
        検査するファイル一覧: &検査するファイルList::try_fromコマンド行の語(&パス一覧)?,
    })?
    .try_画面へ流したまま走らせて終わりを待つ()
}
