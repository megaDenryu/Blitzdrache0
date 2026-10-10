use crate::error::{レンダラーError, 生成要求不一致Error};
use crate::frame_composition::{フレームの処理位置, フレーム構成};

#[test]
fn 粒子素材に粒子の処理位置が無ければ拒否する() {
    let 構成結果 = フレーム構成::try_new(&[フレームの処理位置::影, フレームの処理位置::シーン]);
    let Ok(構成) = 構成結果 else {
        panic!("テスト用フレーム構成を生成できなかった");
    };

    let 結果 = super::checkフレーム構成が素材の要る処理位置を持つか(&構成, [フレームの処理位置::粒子]);
    assert!(matches!(結果, Err(レンダラーError::生成要求不一致(生成要求不一致Error::フレーム構成素材不一致(フレームの処理位置::粒子)))));
}
