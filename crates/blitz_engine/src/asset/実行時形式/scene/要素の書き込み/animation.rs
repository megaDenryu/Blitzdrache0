//! @explain @coupled @see アニメーションクリップの名前・長さ・ループするか・ジョイント別のTRSのキーを、版8の形式で書く。読み取り側の`要素の読み取り::animation`と対になっている。
//! 秒の時刻と値だけを持つ版7までの形式は、古い版のシーンの実物を作るテストだけが `旧版のアニメーションの書き込み` から使う。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版8」

#[path = "animation/channel.rs"]
mod channel;
#[cfg(test)]
#[path = "animation/旧版のアニメーションの書き込み.rs"]
mod 旧版のアニメーションの書き込み;

use crate::asset::アニメーションクリップ;
use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError};
use blitz_math::{クォータニオン, 位置, 位置の毎秒の接線, 倍率の毎秒の接線, 毎秒の接線, 軸ごとの倍率};

use super::super::bytes::書込先;

#[cfg(test)]
pub(crate) use 旧版のアニメーションの書き込み::try_一覧を書く as try_旧版の一覧を書く;

/// @explain アニメーションの節を書く工程の署名。版ごとの組み立てが、その版の形式を書く工程をこの形で受け取る。
pub(in crate::asset::実行時形式::scene) type アニメーション一覧を書く工程 = fn(&mut 書込先, &[アニメーションクリップ], Option<usize>) -> Result<(), シーン内容の読み書きError>;

pub(in crate::asset::実行時形式::scene) fn try_一覧を書く(出力: &mut 書込先, 一覧: &[アニメーションクリップ], ジョイント数: Option<usize>) -> Result<(), シーン内容の読み書きError> {
    出力.try_件数(一覧.len())?;
    for クリップ in 一覧 {
        try_クリップを書く(出力, クリップ, ジョイント数)?;
    }
    Ok(())
}

pub(crate) fn try_クリップを書く(出力: &mut 書込先, クリップ: &アニメーションクリップ, ジョイント数: Option<usize>) -> Result<(), シーン内容の読み書きError> {
    let ジョイント数 = checkジョイント数(クリップ, ジョイント数)?;
    出力.try_件数(クリップ.名前().len())?;
    出力.バイト列(クリップ.名前().as_bytes());
    channel::write時刻(出力, クリップ.長さ());
    出力.u8(u8::from(クリップ.ループするか()));
    出力.try_件数(ジョイント数)?;
    for チャンネル in クリップ.ジョイントチャンネルlist() {
        channel::try_書く(出力, チャンネル.平行移動(), 位置::境界用xyz配列, 位置の毎秒の接線::境界用xyz配列)?;
        channel::try_書く(出力, チャンネル.回転(), クォータニオン::境界用xyzw配列, 毎秒の接線::境界用xyzw配列)?;
        channel::try_書く(出力, チャンネル.スケール(), 軸ごとの倍率::境界用xyz配列, 倍率の毎秒の接線::境界用xyz配列)?;
    }
    Ok(())
}

// @explain @contract スキンが無い、またはジョイントの数とチャンネルの数が合わないクリップを断り、ジョイント数を返す。
fn checkジョイント数(クリップ: &アニメーションクリップ, ジョイント数: Option<usize>) -> Result<usize, シーン内容の読み書きError> {
    let Some(ジョイント数) = ジョイント数 else {
        return Err(アニメーションの読み書きError::スキンなしアニメーション.into());
    };
    let チャンネル数 = クリップ.ジョイントチャンネルlist().len();
    if チャンネル数 != ジョイント数 {
        return Err(アニメーションの読み書きError::アニメーションジョイント数不一致 { チャンネル数, ジョイント数 }.into());
    }
    Ok(ジョイント数)
}
