//! @explain GPU継ぎ目検査が指定する隣接2チャンクと詳細段を、CLI文字列から型付き設定へ変換する。

use std::slice::Iter;

use blitz_engine::チャンク座標;
use blitz_render::地形詳細段;

use super::値の引数::try_次の値を読む;
use super::{ストリーミングの指定の解析Error, 詳細段継ぎ目検査設定};

pub(super) fn try_parse引数(引数: &mut Iter<String>) -> Result<詳細段継ぎ目検査設定, ストリーミングの指定の解析Error> {
    let x1 = try_成分を読む(引数, "--lod-crack-pair", "一方X")?;
    let z1 = try_成分を読む(引数, "--lod-crack-pair", "一方Z")?;
    let 詳細度1 = try_u8を読む(引数, "一方の詳細段")?;
    let x2 = try_成分を読む(引数, "--lod-crack-pair", "他方X")?;
    let z2 = try_成分を読む(引数, "--lod-crack-pair", "他方Z")?;
    let 詳細度2 = try_u8を読む(引数, "他方の詳細段")?;
    Ok(詳細段継ぎ目検査設定 {
        一方座標: チャンク座標::new(x1, z1),
        一方の詳細段: 地形詳細段::from番号(詳細度1),
        他方座標: チャンク座標::new(x2, z2),
        他方の詳細段: 地形詳細段::from番号(詳細度2),
        欠落座標: None,
    })
}

pub(super) fn try_欠落引数を処理する(引数: &mut Iter<String>) -> Result<チャンク座標, ストリーミングの指定の解析Error> {
    let x = try_成分を読む(引数, "--lod-crack-missing", "欠落X")?;
    let z = try_成分を読む(引数, "--lod-crack-missing", "欠落Z")?;
    Ok(チャンク座標::new(x, z))
}

fn try_成分を読む(引数: &mut Iter<String>, 引数名: &str, 名前: &str) -> Result<i32, ストリーミングの指定の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, ストリーミングの指定の解析Error::詳細段継ぎ目検査不正)?;
    値.parse().map_err(|_| ストリーミングの指定の解析Error::詳細段継ぎ目検査不正(format!("{名前}: {値}")))
}

fn try_u8を読む(引数: &mut Iter<String>, 名前: &str) -> Result<u8, ストリーミングの指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--lod-crack-pair", ストリーミングの指定の解析Error::詳細段継ぎ目検査不正)?;
    let 詳細段 = 値.parse().map_err(|_| ストリーミングの指定の解析Error::詳細段継ぎ目検査不正(format!("{名前}: {値}")))?;
    if 詳細段 > 4 {
        return Err(ストリーミングの指定の解析Error::詳細段継ぎ目検査不正(format!("{名前}が最も粗い詳細段4を超える: {詳細段}")));
    }
    Ok(詳細段)
}
