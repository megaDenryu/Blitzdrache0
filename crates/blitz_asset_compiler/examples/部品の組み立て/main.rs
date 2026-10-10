//! `cargo xtask part-assembly`から呼ばれる組み立ての突き合わせ器。
//! 受け取るのは正解表のパスと部品のglbのパスの並び、返すのは突き合わせの結果と、食い違いがあれば非0の終了コードである。
//!
//! **本体側は正解を持っていない。** 接合点だけから組み上げた結果が元の建物と同じかは、Blender側が
//! 分解する前の建物から採った姿勢と突き合わせて初めて分かる。正解表のパスを引数で受けるのは、
//! 外部リポジトリの置き場を本体のコードへ焼かないためである。

mod assignment;
mod comparison;
mod frame_recipe;
mod recipe_choice;
mod report;
mod tavern_recipe;
mod tolerance;
mod tree_recipe;
#[path = "ベイの面def.rs"]
mod ベイの面def;
#[path = "壁へ飾りを差し込む指示.rs"]
mod 壁へ飾りを差し込む指示;
#[path = "姿勢の食い違い.rs"]
mod 姿勢の食い違い;
#[path = "接触の検査.rs"]
mod 接触の検査;
#[path = "煙突を組み付ける指示.rs"]
mod 煙突を組み付ける指示;
#[path = "部品ごとの箱def.rs"]
mod 部品ごとの箱def;
#[path = "骨格方式の共有する指示の並び.rs"]
mod 骨格方式の共有する指示の並び;
#[path = "骨格方式の接合の指示.rs"]
mod 骨格方式の接合の指示;
#[path = "骨格方式の部品の表記.rs"]
mod 骨格方式の部品の表記;

use blitz_assembly::{展開器, 部品の境界箱};
use blitz_asset_compiler::{組み立ての正解表のファイル, 部品のglTFのファイル, 部品カタログの読み込み係};
use blitz_engine::個体配置;
use blitz_file::絶対ファイルパス;
use std::collections::BTreeMap;

use comparison::突き合わせの結果;
use recipe_choice::try_正解表の識別子から手順を選ぶ;
use report::{接触を報告する, 結果を報告する};
use 接触の検査::接触の検査結果;
use 部品ごとの箱def::部品ごとの箱;

fn main() {
    let 引数一覧: Vec<String> = std::env::args().skip(1).collect();
    let Some((正解表のパス, 部品のパス一覧)) = 引数一覧.split_first() else {
        eprintln!("[part_assembly] 使い方: part_assembly <組み立ての正解表のjson> <部品のglb> ...");
        std::process::exit(2);
    };
    if 部品のパス一覧.is_empty() {
        eprintln!("[part_assembly] 部品のパスが1つも無い");
        std::process::exit(2);
    }
    match try_突き合わせを走らせる(正解表のパス, 部品のパス一覧) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(理由) => {
            eprintln!("[part_assembly] 突き合わせを走らせられない: {理由}");
            std::process::exit(1);
        }
    }
}

fn try_突き合わせを走らせる(正解表のパス: &str, 部品のパス一覧: &[String]) -> Result<bool, String> {
    // 前提: 正解表と部品のパスは起動引数が名指す。絶対パスへ直すのはこの1回である。
    let 正解表のファイル = 絶対ファイルパス::try_from起動引数(正解表のパス).map_err(|誤り| 誤り.to_string())?;
    let 正解表 = 組み立ての正解表のファイル::new(&正解表のファイル).try_正解表を読み取る().map_err(|誤り| 誤り.to_string())?;
    let パス一覧 = 部品のパス一覧.iter().map(絶対ファイルパス::try_from起動引数).collect::<Result<Vec<_>, _>>().map_err(|誤り| 誤り.to_string())?;
    let カタログ = 部品カタログの読み込み係::fromファイルの並び(&パス一覧).try_組み上げる().map_err(|誤り| 誤り.to_string())?;
    let 手順 = try_正解表の識別子から手順を選ぶ(正解表.組み立ての識別子())?;
    let 根の配置 = 個体配置::try_new([0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0; 3]).map_err(|誤り| 誤り.to_string())?;
    let 配置表 = 展開器::fromカタログ(カタログ).try_手順を展開する(&手順, 根の配置).map_err(|誤り| 誤り.to_string())?;
    let 結果 = 突き合わせの結果::配置表と正解表を突き合わせる(&配置表, &正解表);
    let 箱の表 = try_境界箱を全件読む(&パス一覧)?;
    let 箱一覧 = 部品ごとの箱::from配置表と箱の表(&配置表, &箱の表);
    let 接触 = 接触の検査結果::from手順と部品ごとの箱(&手順, &箱一覧);
    let 突き合わせは合格か = 結果を報告する(&正解表, &結果);
    let 接触は合格か = 接触を報告する(&接触);
    Ok(突き合わせは合格か && 接触は合格か)
}

fn try_境界箱を全件読む(パス一覧: &[絶対ファイルパス]) -> Result<BTreeMap<String, 部品の境界箱>, String> {
    let mut 表 = BTreeMap::new();
    for パス in パス一覧 {
        let ファイル = 部品のglTFのファイル::new(パス);
        let 識別子 = ファイル.try_to部品id().map_err(|誤り| 誤り.to_string())?;
        let 箱 = ファイル.try_境界箱を読み取る().map_err(|誤り| 誤り.to_string())?;
        表.insert(識別子.文字列().to_string(), 箱);
    }
    Ok(表)
}
