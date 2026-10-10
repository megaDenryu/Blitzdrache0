//! OW4補遺6eの検収入口。通常の描画対象が1件も可視でないフレームで、布のシーン描画とシャドウ記録が成立することを確かめる。
//! 群がカメラ視錐台にもどの距離区分のライト視錐台にも入らないシーンを、布ありと布なしで1回ずつ描き、シーンと全距離区分の発行数が0であることと、
//! 布ありの実行だけが画素を描くことを見る。布なしの実行は、描くものが1つも無いシャドウパスが消去だけを行う経路の検査でもある。
//! 判定の中身は`judgment`にある。

mod error;
mod judgment;

use blitz_file::絶対ファイルパス;
use std::process::ExitCode;

use error::描画入力が空のフレームの布の検収Error;

use crate::acceptance::{描画フレーム数, 描画検収の実行環境, 検収の1回の実行, 検収の実行名, 検収シーン名};
use crate::vegetation_run;
use crate::verify::検証の出力ルート;

/// 群がどちらの視錐台にも入らないシーン。中身は`vegetation_4`と同じ4個体の群であり、名前だけが違う。
/// 名前が`vegetation`で始まらないため、初期カメラは既定の「原点を+Z側3メートルから見る」姿勢になり、
/// 影の範囲も既定の「世界原点を中心とした半幅4メートル」になる(`crates/blitz_app/src/app/scene_camera.rs`・
/// `crates/blitz_app/src/app/scene_lighting.rs`)。群はチャンク中央(50, 0, 50)へ敷かれるため、カメラの背後にあり、
/// 影の範囲からも外れる。布は既定カメラの正面へ垂れるため、群が1体も描かれないフレームでも布だけが画素に出る。
const シーンの名前: &str = "instance_all_culled";
const シーン: 検収シーン名 = 検収シーン名::new(シーンの名前);
const フレーム数: 描画フレーム数 = 描画フレーム数::new(12);
const 布ありの引数: [&str; 4] = ["--no-post", "--report-draw-issue", "--report-memory", "--cloth"];
const 布なしの引数: [&str; 3] = ["--no-post", "--report-draw-issue", "--report-memory"];

pub fn 視錐台外の布描画を確認する() -> ExitCode {
    match try_検収する(&検証の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] cloth-empty成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] cloth-empty失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &検証の出力ルート) -> Result<String, 描画入力が空のフレームの布の検収Error> {
    if !crate::gen_source_assets::検証用ソースアセットを生成して成否を返す() || !crate::compile_assets::植生世界を既定で生成する() {
        return Err(描画入力が空のフレームの布の検収Error::検証用アセットを生成できなかった);
    }
    let 実行環境 = vegetation_run::try_植生世界の実行環境を作る(出力ルート, 出力ルート.置き場().視錐台外の布の検収().このディレクトリ().clone())?;
    let シェーダー入口 = crate::shader_copy::try_一時コピーを作る(出力ルート.置き場().視錐台外の布の検収のシェーダー().このディレクトリ()).map_err(描画入力が空のフレームの布の検収Error::シェーダーの一時コピーを作れなかった)?;

    let 布あり = try_描く(&実行環境, "cloth", &シェーダー入口, &布ありの引数)?;
    let 布なし = try_描く(&実行環境, "no_cloth", &シェーダー入口, &布なしの引数)?;
    let 布あり計数 = crate::report_parse::try_終了時報告から計数報告を取り出す(布あり.報告())?;
    let 布なし計数 = crate::report_parse::try_終了時報告から計数報告を取り出す(布なし.報告())?;
    judgment::check入力が空であること("布あり", &布あり計数)?;
    judgment::check入力が空であること("布なし", &布なし計数)?;
    judgment::check布の段階切替("布あり", &布あり計数, true)?;
    judgment::check布の段階切替("布なし", &布なし計数, false)?;
    let 布の画素数 = judgment::check布だけが画素を描くこと(布あり.画像(), 布なし.画像())?;
    Ok(format!(
        "{シーンの名前}はシーンと全距離区分のどれも候補{}体・可視0体・発行0件で、布ありの実行だけが{布の画素数}画素を描いた(布ありはどのパスもパイプライン切替1回・描画1回、布なしはどちらも0回。検証層の指摘は両実行とも0件)",
        布あり計数.シーン.候補数
    ))
}

fn try_描く(実行環境: &描画検収の実行環境, 名前: &str, シェーダー入口: &絶対ファイルパス, 追加引数: &[&str]) -> Result<検収の1回の実行, 描画入力が空のフレームの布の検収Error> {
    let 実行 = 実行環境.try_描いて読み戻す(検収の実行名::try_new(名前)?, &vegetation_run::植生世界の起動指定を組み立てる(シーン, フレーム数, シェーダー入口, 追加引数))?;
    実行.報告().画面へ流す();
    Ok(実行)
}
