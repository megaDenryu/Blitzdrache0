//! UV の下地へ送る画素。区画の格子を SengenEgui の位置と行順の不透明な画素へ写す。
//! 参照: モデル編集の道具のテクスチャと材質の「境目の契約の設計」の判断14。

use blitz_model_editing_core::{区画の位置, 画像, 画像の区画, 画像の寸法};
use blitz_model_editing_view::送った区画の列;
use sengen_egui::{画素の並び, 画素の位置, 画素数の寸法};

pub(super) fn 区画の左上(位置: 区画の位置) -> 画素の位置 {
    let 一辺 = 画像の区画::一辺の画素の数;
    画素の位置::生成する(u32::from(位置.列() * 一辺), u32::from(位置.行() * 一辺))
}

pub(super) fn 全体の画素(画像: &画像, 送った: &送った区画の列) -> Vec<u8> {
    let 寸法 = 画像.寸法();
    let mut 全体 = vec![0; 寸法.calc画素のバイト数()];
    let 一行 = usize::from(寸法.幅()) * 4;
    for ((位置, _), 区画) in 画像.iter区画().zip(送った.iter送った区画()) {
        let 一辺 = 画像の区画::一辺の画素の数;
        let 先頭 = usize::from(位置.行() * 一辺) * 一行 + usize::from(位置.列() * 一辺) * 4;
        let 行幅 = usize::from(区画.寸法().幅()) * 4;
        for (行, 元) in 区画.画素().chunks_exact(行幅).enumerate() {
            let 始まり = 先頭 + 行 * 一行;
            全体[始まり..始まり + 行幅].copy_from_slice(元);
        }
    }
    全体
}

pub(super) fn 不透明な画素の並び(寸法: 画像の寸法, 画素: &mut [u8]) -> 画素の並び<'_> {
    for 色 in 画素.chunks_exact_mut(4) {
        色[3] = u8::MAX;
    }
    let 寸法 = 画素数の寸法::生成する(u32::from(寸法.幅()), u32::from(寸法.高さ()));
    match 画素の並び::赤緑青と不透明度のバイト列から作る(寸法, 画素) {
        Ok(並び) => 並び,
        Err(理由) => panic!("画像の寸法と RGBA8 のバイト数が食い違った: {理由}"),
    }
}
