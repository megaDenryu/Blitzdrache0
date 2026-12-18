//! @purpose @coupled @see 描画定数16バイトのCPU側の列と、シェーダー宣言との一致の回帰テスト。
//! 材質レコード添字が基準原点の余白と同じ位置にあることを数値で固定するのは、位置がずれると基準原点のwを添字として
//! 読むことになり、値化けとしてしか現れないためである。
//! 参照: `crate::vulkan::シーン描画定数`

use blitz_math::{大域メートル, 大域ワールド位置};

use super::シェーダー定数のバイト並びtest準備::{f32を読む, u32を読む, 開始位置を確かめる};
use crate::vulkan::カメラ相対の基準原点::カメラ相対の基準原点;
use crate::vulkan::シェーダー構造体の並び::読み取る;
use crate::vulkan::シーン描画定数::{シーン描画定数, バイト長};

const 描画定数の原文: &str = include_str!("../../../../../shaders/scene_draw_constants.slang");

#[test]
fn 描画定数の各値が決めた開始位置へ並ぶ() {
    let バイト列 = シーン描画定数::from検査用の固定値().バイト列();
    assert_eq!(バイト列.len(), 16);
    assert_eq!(f32を読む(&バイト列, 0), 30.0);
    assert_eq!(f32を読む(&バイト列, 4), 31.0);
    assert_eq!(f32を読む(&バイト列, 8), 32.0);
    assert_eq!(u32を読む(&バイト列, 12), 7);
}

#[test]
fn 描画定数の宣言がcpu側と同じ並びである() {
    let 並び = match 読み取る(描画定数の原文, "SceneDrawConstants") {
        Ok(並び) => 並び,
        Err(エラー) => panic!("SceneDrawConstantsの宣言を読めない: {エラー}"),
    };
    assert_eq!(u32::try_from(並び.バイト長), Ok(バイト長));
    開始位置を確かめる(&並び, "position", 0);
    開始位置を確かめる(&並び, "materialRecordIndex", 12);
}

/// @contract 基準原点は世界原点からカメラ大域原点を引いた値であるため、カメラを負の位置へ置くと基準原点が正の値になる。
impl シーン描画定数 {
    fn from検査用の固定値() -> Self {
        let カメラ大域原点 = 大域ワールド位置::new(大域メートル::new(-30.0), 大域メートル::new(-31.0), 大域メートル::new(-32.0));
        let 基準原点 = match カメラ相対の基準原点::try_from世界原点(カメラ大域原点) {
            Ok(値) => 値,
            Err(エラー) => panic!("基準原点を作れない: {エラー}"),
        };
        Self::new(基準原点, 7)
    }
}
