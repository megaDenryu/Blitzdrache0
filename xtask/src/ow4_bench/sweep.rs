//! 物量点の列を順に測って結果へ集める工程。受け取るのは物量点の列と計測条件、返すのは物量点ごとの結果である。
//! 支度(ソースアセットの生成・リリースビルド・出力先の作成・シェーダーの一時コピー)を1度だけ済ませてから、
//! 物量点ごとにアセットを焼いて反復回数だけ走らせる。何を表に出すかと折れ点の裁定は呼び出し元と人が持つ。

use crate::asset_generator::同居植生の個体数;
use crate::release_build::計測の出力のパス;
use blitz_file::絶対ファイルパス;

use super::error::物量計測Error;
use super::反復回数;
use super::{condition, point, run, validation};
use crate::verify::検証の出力ルート;

pub(super) fn try_測る(出力ルート: &検証の出力ルート, 物量点一覧: &[usize], 条件: &condition::計測条件) -> Result<Vec<point::物量点の結果>, 物量計測Error> {
    if !crate::gen_source_assets::検証用ソースアセットを生成して成否を返す() {
        return Err(物量計測Error::検証用ソースアセットを生成できなかった);
    }
    crate::release_build::try_計測用に構築する("ow4-bench").map_err(物量計測Error::計測用の構築が失敗した)?;
    let 出力先 = 出力ルート.置き場().植生密度別の計測();
    出力先.このディレクトリ().try_ディレクトリを作る().map_err(|誤り| 物量計測Error::出力先を作れなかった {
        パス: 出力先.このディレクトリ().clone(), 誤り
    })?;
    let シェーダー入口 = crate::shader_copy::try_一時コピーを作る(出力ルート.置き場().植生密度別の計測のシェーダー().このディレクトリ()).map_err(物量計測Error::シェーダーの一時コピーを作れなかった)?;
    物量点一覧.iter().map(|個体数| try_一物量点を測る(出力先, &シェーダー入口, *個体数, 条件)).collect()
}

fn try_一物量点を測る(出力先: &計測の出力のパス, シェーダー入口: &絶対ファイルパス, チャンクあたり個体数: usize, 条件: &condition::計測条件) -> Result<point::物量点の結果, 物量計測Error> {
    let アセットルート = 出力先.条件ごとの子のディレクトリ(format!("assets_{チャンクあたり個体数}"));
    if !crate::compile_assets::地形世界を個体数指定で生成する(&アセットルート, 同居植生の個体数::new(チャンクあたり個体数)) {
        return Err(物量計測Error::物量点の実行時アセットを生成できなかった { チャンクあたり個体数 });
    }
    let 検査候補数 = validation::try_検査する(&アセットルート, シェーダー入口, 条件)?;
    let 実行一覧 = (1..=反復回数)
        .map(|回| run::try_走らせる(出力先, &format!("x{チャンクあたり個体数}_{回}"), &アセットルート, シェーダー入口, 条件))
        .collect::<Result<Vec<run::一回の実行>, 物量計測Error>>()?;
    Ok(point::物量点の結果 {
        名前: format!("チャンクあたり{チャンクあたり個体数}体"),
        チャンクあたり個体数,
        検査候補数,
        実行一覧,
    })
}
