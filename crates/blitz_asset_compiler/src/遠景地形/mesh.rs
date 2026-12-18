//! @explain 沈めた粗い格子を通常メッシュへ変換する。

use blitz_engine::メッシュデータ;
use blitz_math::{ワールド, 位置, 大域メートル, 大域ワールド位置};

use super::error::遠景のコンパイルError;
use super::grid::遠景格子;
use super::sink::頂点ごとの沈み;
use super::vertex::頂点の素材;
use super::粗い格子点の添字def::粗い格子点の添字;

pub(super) fn try_沈めたメッシュを作る(格子: &遠景格子, 沈み: &頂点ごとの沈み) -> Result<メッシュデータ, 遠景のコンパイルError> {
    let 格子原点 = try_calc格子原点の局所位置(格子)?;
    let mut 頂点一覧 = Vec::new();
    for 南 in 0..=格子.南セル数 {
        for 東 in 0..=格子.東セル数 {
            頂点一覧.push(頂点の素材::try_calc(格子, 沈み, 格子原点, 粗い格子点の添字::default().with東添字(東).with南添字(南))?.try_頂点属性へ書き出す()?);
        }
    }
    Ok(メッシュデータ::from単一プリミティブ(頂点一覧, try_インデックス一覧を作る(格子)?, None))
}

/// @explain @purpose 高さ場の諸元が持つ大域の格子原点を、世界原点からの局所位置へ狭める。頂点ごとに諸元を読み直さないよう1度だけ求める。
fn try_calc格子原点の局所位置(格子: &遠景格子) -> Result<位置<ワールド>, 遠景のコンパイルError> {
    let 諸元 = 格子.諸元();
    let 大域の格子原点 = 大域ワールド位置::new(諸元.格子原点の東成分(), 大域メートル::new(0.0), 諸元.格子原点の南成分());
    Ok(大域の格子原点.try_to局所ワールド位置(大域ワールド位置::原点())?)
}

fn try_インデックス一覧を作る(格子: &遠景格子) -> Result<Vec<u32>, 遠景のコンパイルError> {
    let mut インデックス一覧 = Vec::new();
    for 南 in 0..格子.南セル数 {
        for 東 in 0..格子.東セル数 {
            let 北西の格子点 = 粗い格子点の添字::default().with東添字(東).with南添字(南);
            let 北西 = try_to頂点のインデックス(格子, 北西の格子点)?;
            let 北東 = try_to頂点のインデックス(格子, 北西の格子点.with東添字(東 + 1))?;
            let 南西 = try_to頂点のインデックス(格子, 北西の格子点.with南添字(南 + 1))?;
            let 南東 = try_to頂点のインデックス(格子, 北西の格子点.with東添字(東 + 1).with南添字(南 + 1))?;
            インデックス一覧.extend_from_slice(&[北西, 南西, 南東, 北西, 南東, 北東]);
        }
    }
    Ok(インデックス一覧)
}

fn try_to頂点のインデックス(格子: &遠景格子, 格子点: 粗い格子点の添字) -> Result<u32, 遠景のコンパイルError> {
    u32::try_from(格子.try_頂点添字(格子点)?).map_err(|_| 遠景のコンパイルError::格子添字表現不能)
}
