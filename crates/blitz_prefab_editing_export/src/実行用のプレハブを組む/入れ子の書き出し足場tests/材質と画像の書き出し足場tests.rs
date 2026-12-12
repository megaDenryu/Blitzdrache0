//! 足場: 箱の面に2つの材質とUVを設定し、両方の材質が同じ基本色の画像を使うプレハブを2つ入れ子に置き、別のプレハブの同じ番号の材質と画像が混ざらないこと(設計書の決め5・衝突カード C3)を確かめる。確かめ終えたら消す。
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::MEntity;
use blitz_model_editing_core::{
    UVの層, モデルのUVCommand, モデルの材質Command, モデルの材質の層Command, モデルの画像Command, モデル全体の値Command, 区画の位置, 属性の層, 形Command, 手動編集の層, 操作の層の中身,
    書き換える区画Map, 材質, 材質の名前, 材質の層, 材質の識別子, 画像, 画像の区画, 画像の名前, 画像の寸法, 画像の識別子, 画素の色, 箱へ足す操作, 線形の色, 選んだ要素, 面の材質,
};
use blitz_prefab_editing_core::{プレハブ, プレハブCommand};

use super::{当てる, 焼く, 箱, 置く};
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;
use blitz_model_editing_core::{形の識別子, 層の識別子, 操作の層の添字};
fn 層を足す(元: プレハブ, 形: 形の識別子, 中身: 操作の層の中身) -> (プレハブ, 層の識別子) {
    let 映す形 = 元.find映している形(形).unwrap();
    let 層 = 映す形.次に足す層の識別子();
    let 添字 = 操作の層の添字::from添字(映す形.積み重ね().操作の層list().len());
    (当てる(元, プレハブCommand::形 { 形, コマンド: 形Command::層を足す { 添字, 層, 中身 } }), 層)
}

const 基本色の画素: [u8; 16] = [10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255];

fn 画像を足す(元: プレハブ, 濃さ: u8) -> (プレハブ, 画像の識別子) {
    let 識別子 = 元.モデル全体の値().名前付きの画像map().次に発行する識別子();
    let 寸法 = 画像の寸法::default().try_with幅(2).and_then(|値| 値.try_with高さ(2)).unwrap_or_else(|理由| panic!("{理由}"));
    let コマンド = モデルの画像Command::画像を足す {
        画像: 識別子,
        名前: 画像の名前::try_from文字列("木目").unwrap_or_else(|理由| panic!("{理由}")),
        中身: 画像::from一色(寸法, 画素の色::default()),
    };
    let 元 = 当てる(元, プレハブCommand::モデル全体の値(モデル全体の値Command::画像(コマンド)));
    let 区画 = 画像の区画::try_from寸法と画素(寸法, 基本色の画素.map(|値| 値.saturating_sub(濃さ)).to_vec().into_boxed_slice()).unwrap_or_else(|理由| panic!("{理由}"));
    let 区画map = 書き換える区画Map::try_from区画map(BTreeMap::from([(区画の位置::default(), Arc::new(区画))])).unwrap_or_else(|理由| panic!("{理由}"));
    let コマンド = モデルの画像Command::画像の区画を書き換える { 画像: 識別子, 区画map };
    (当てる(元, プレハブCommand::モデル全体の値(モデル全体の値Command::画像(コマンド))), 識別子)
}

fn 材質を足す(元: プレハブ, 画像: 画像の識別子, 名前: &str, 基本色: [f32; 3]) -> (プレハブ, 材質の識別子) {
    let 識別子 = 元.モデル全体の値().材質map().次に発行する識別子();
    let 値 = 材質::from名前(材質の名前::try_from文字列(名前).unwrap_or_else(|理由| panic!("{理由}")))
        .with基本色(線形の色::try_from成分(基本色).unwrap_or_else(|理由| panic!("{理由}"))).with基本色の画像(Some(画像));
    let コマンド = プレハブCommand::モデル全体の値(モデル全体の値Command::材質(モデルの材質Command::材質を足す { 材質: 識別子, 値 }));
    (当てる(元, コマンド), 識別子)
}

fn 箱に材質と画像を付ける(元: プレハブ, 濃さ: u8) -> プレハブ {
    let (元, 画像) = 画像を足す(元, 濃さ);
    let (元, 木) = 材質を足す(元, 画像, "木", [0.6, 0.3, 0.1]);
    let (元, 塗装) = 材質を足す(元, 画像, "塗装", [0.2, 0.4, 0.8]);
    let 形 = 元.findゲームオブジェクトの映している形(ゲームオブジェクトの識別子::from番号(1)).unwrap_or_else(|| panic!("机は天板を持つ")).形の識別子();
    let (元, uv) = 層を足す(元, 形, 操作の層の中身::UVの層(UVの層::default()));
    let 元 = 当てる(元, プレハブCommand::形 { 形, コマンド: 形Command::UV(モデルのUVCommand::UVを投影する { 層: uv }) });
    let (元, 箱) = 層を足す(元, 形, 操作の層の中身::手動編集(手動編集の層::default()));
    let (mut 元, 層) = 層を足す(元, 形, 操作の層の中身::属性の層(属性の層::材質(材質の層::default())));
    for (添字, 材質) in [塗装, 木].into_iter().enumerate() {
        let 映す形 = 元.find映している形(形).unwrap_or_else(|| panic!("天板がある"));
        let 面 = 映す形.計算したメッシュ().面list().iter().nth(添字).unwrap_or_else(|| panic!("天板に面がある")).識別子().clone();
        let コマンド = 形Command::箱へ操作を足す { 箱, 操作: 箱へ足す操作::選ぶ(選んだ要素::面([面].into_iter().collect())) };
        元 = 当てる(元, プレハブCommand::形 { 形, コマンド });
        let コマンド = 形Command::材質の層(モデルの材質の層Command::選んだ面へ材質を割り当てる { 層, 割り当て: 面の材質::割り当てあり(材質) });
        元 = 当てる(元, プレハブCommand::形 { 形, コマンド });
    }
    元
}

#[test]
fn 別のファイルの同じ番号の材質と画像を分ける() {
    let 左 = 箱に材質と画像を付ける(箱(2), 0);
    let 右 = 箱に材質と画像を付ける(箱(3), 64);
    let 元 = 置く(置く(箱(1), &左, Default::default()), &右, Default::default());
    let 結果 = 焼く(&元, &[&左, &右]).unwrap();
    let 表 = 結果.実行用のプレハブ().材質の表();
    assert_eq!(表.len(), 5);
    let 画像: Vec<_> = 表[1..].iter().map(|材質| {
        let blitz_engine::マテリアルデータ::金属粗さPBR(値) = 材質 else { panic!("基本色の画像がない材質") };
        値.ベースカラー.as_ref().unwrap()
    }).collect();
    assert_eq!(画像[0], 画像[1]);
    assert_eq!(画像[2], 画像[3]);
    assert_ne!(画像[0], 画像[2]);
}
