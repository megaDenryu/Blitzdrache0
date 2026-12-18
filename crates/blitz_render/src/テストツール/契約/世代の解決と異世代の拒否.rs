//! @contract 世代の解決の検査。段4aの(iv)解決結果が世代型付きであり異世代の混在を拒むことを固定する。

#![allow(clippy::unwrap_used)]

use crate::error::材質資源表Error;
use crate::vulkan::材質資源表::大域材質id::大域材質ID;
use crate::vulkan::材質資源表::資源表世代id::資源表世代ID;
use crate::vulkan::材質資源表::資源表世代の構築::try_資源表世代を構築する;
use crate::テクスチャ素材def::テクスチャ用途;

use super::材質資源表の供給元test準備::検査用供給元;
use super::材質資源表の梱包材料test準備::{余裕のあるレイアウト容量, 検査用素材};
use crate::vulkan::材質資源表::梱包対象材質::梱包対象材質;

#[test]
fn 解決結果は世代型付きであり異世代の参照を拒む() {
    let 素材 = 検査用素材(テクスチャ用途::色);
    let mut 供給元 = 検査用供給元::常に成功する();
    let 世代1 = try_資源表世代を構築する(&mut 供給元, 資源表世代ID::最初(), 余裕のあるレイアウト容量(), &[梱包対象材質::from番号とベースカラー(1, Some(&素材))]).unwrap();
    let 世代2 = try_資源表世代を構築する(&mut 供給元, 資源表世代ID::最初().try_次を作る().unwrap(), 余裕のあるレイアウト容量(), &[梱包対象材質::from番号とベースカラー(1, Some(&素材))]).unwrap();

    let 参照 = 世代1.try_解決する(大域材質ID::new(1)).unwrap();
    assert_eq!(参照.世代id(), 世代1.世代id());
    assert!(世代1.try_描画へ渡す解決(参照).is_ok());
    assert_eq!(
        世代2.try_描画へ渡す解決(参照).unwrap_err(),
        材質資源表Error::異世代の混在 {
            参照の世代: 世代1.世代id().番号(),
            束縛する世代: 世代2.世代id().番号(),
        }
    );
}
