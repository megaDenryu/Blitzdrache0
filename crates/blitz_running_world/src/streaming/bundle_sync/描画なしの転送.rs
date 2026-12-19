//! @explain 継ぎ目検査で描画を除外したチャンクについて、準備済みデータの取り出しとGPU転送完了の報告だけを担当する。

use blitz_engine::{ストリーミング調停, チャンク座標};

use crate::動いている世界Error;

pub(super) fn try_描画せず転送を完了する(調停: &mut ストリーミング調停, 座標: チャンク座標) -> Result<(), 動いている世界Error> {
    let Some(_地形と中身) = 調停.try_take_gpu転送するチャンクの地形と中身(座標)? else {
        return Err(動いている世界Error::ストリーミング準備済みデータ不在(座標));
    };
    調停.try_gpu転送の完了を報告する(座標)?;
    Ok(())
}
