//! glTF の取り込みで生まれた形の共有を外して、選びと表示が揃うことを確かめる。
#![allow(clippy::unwrap_used)]

#[path = "形の共有足場tests/準備.rs"]
mod 準備;

use std::sync::Arc;

use blitz_editor_core::{欄の値, 開いているファイルの管理};
use blitz_editor_view::{ファイルを映すパネルが求める操作, ファイルを映すパネルの値, ファイルを映すパネルの変更};
use blitz_math::{クォータニオン, ラジアン, 方向, 符号付きの座標軸};
use blitz_model_editing_core::試しの姿勢;
use blitz_prefab_editing_core::{プレハブ, プレハブCommand, 木Command};

use super::木の一覧のパネル;
use super::木の一覧の描画材料def::木の一覧の描画材料;
use self::準備::一時フォルダー;
use crate::モデル編集のパネル;
use crate::モデル編集のパネルの変更def::モデル編集のパネルの変更;
use crate::モデル編集の描画材料def::モデル編集の描画材料;
use crate::映しているプレハブdef::映しているプレハブ;
use crate::選んだシェイプキーdef::選んだシェイプキー;
use crate::選んだ層def::選んだ層;
use crate::選んだ骨def::選んだ骨;
use crate::骨の部分def::骨の部分;

#[test]
fn gltfで共有した形を外して選びを保ち取り消す() {
    let 一時 = 一時フォルダー::作る("共有");
    let (mut 管理, ファイル) = 一時.プレハブを開く();
    let 骨 = 一時フォルダー::骨を1本持つ骨格を結ぶ(&mut 管理, ファイル);
    let 木の一覧 = 木の一覧のパネル::default().with映すファイル(ファイル);
    let gltf = 一時.読んだファイル("共有.glb", 共有する三角形のglb());
    let (_, mut 求めたもの) = 木の一覧.apply読み込んだgltfファイル(ファイル, &gltf, &管理).into新しい値と求めたもの();
    let 根 = 求めたもの.take選びを替える要求list().pop().unwrap().into新しい選び().unwrap();
    let 操作list = 求めたもの.take求める操作list();
    let [ファイルを映すパネルが求める操作::コマンドを適用して完了を知らせる { コマンド, .. }] = 操作list.as_slice() else {
        panic!("取り込みを求める操作が1つ必要");
    };
    let 開いている = 管理.findファイルmut(ファイル).unwrap().開いている編集ファイルmut::<プレハブ>();
    開いている.try_applyコマンド(コマンド.clone()).unwrap();
    let &[片方, もう片方, 鏡写し] = 開いている.ファイル().木().find子list(根).unwrap() else {
        panic!("取り込んだ根の子が3つ必要");
    };

    let 木の一覧 = 木の一覧.with選び(ファイル, Some(片方), &管理).with開いているファイルの管理に揃えた値(&管理);
    assert_eq!(表示される共有の文(&木の一覧, &管理), vec![(片方, "(形を2つで共有)".to_owned()), (もう片方, "(形を2つで共有)".to_owned())]);
    let 映している = 映しているプレハブ::find(&管理, Some(ファイル)).unwrap();
    let 揃え直した木の一覧 = 木の一覧.with開いているファイルの管理に揃えた値(&管理);
    assert!(Arc::ptr_eq(&木の一覧.共有の数の控え.calc共有の数map(&映している), &揃え直した木の一覧.共有の数の控え.calc共有の数map(&映している)));

    let パネル = モデル編集のパネル::default().with映すファイル(ファイル).with選び(ファイル, Some(片方), &管理);
    let 旧形 = パネル.選び().find映しているファイル(&管理).unwrap().ファイルの中の形の識別子();
    let シェイプキー = 一時フォルダー::共有している形にシェイプキーを足す(&mut 管理, 旧形);
    let パネル = パネル.with開いているファイルの管理に揃えた値(&管理);
    let 形のファイル = パネル.選び().find映しているファイル(&管理).unwrap();
    let 骨格 = 形のファイル.指す骨格のファイル();
    let 骨格 = 骨格.表示に使うモデルの骨格();
    let 回転 = クォータニオン::try_from方向のまわりの角度(方向::from符号付きの座標軸(符号付きの座標軸::第一軸の正), ラジアン::new(0.5)).unwrap();
    let 姿勢 = 試しの姿勢::default().with骨の回転を置いた(骨, 回転);
    let 骨の選択 = 選んだ骨::from骨と部分(骨, 骨の部分::骨全体);
    let 層 = 選んだ層::from形と層(旧形, シェイプキー.層());
    let パネル = パネル
        .with選んだ骨と試しの姿勢(パネル.選んだ骨と試しの姿勢().with選んだ骨(Some(骨の選択), 骨格).with試しの姿勢(&姿勢, 骨格))
        .with選んだ層と一時状態(パネル.選んだ層と一時状態().with選んだ層(Some(層)))
        .withシェイプキーの欄(
            パネル.シェイプキーの欄().with名前の下書き(欄の値::文字列("下書き".to_owned()))
                .with比べ方を切り替えた()
                .with選んだシェイプキー(Some(選んだシェイプキー::from形とシェイプキー(旧形, シェイプキー))),
        );
    let (数, 押下) = モデル編集の描画材料::find共有の行(&パネル, &パネル.選び().findプレハブの映し方(&管理)).unwrap();
    assert_eq!(数.数(), 2);
    let 変更 = ファイルを映すパネルの変更::from変更(モデル編集のパネルの変更::形の共有を外すボタンを押した(押下));
    let 別の物 = パネル.with選び(ファイル, Some(もう片方), &管理);
    let (_, mut 古い押下) = 別の物.apply変更(&変更, &管理).into新しい値と求めたもの();
    assert!(古い押下.take求める操作list().is_empty());

    let (新しいパネル, mut 求めたもの) = パネル.apply変更(&変更, &管理).into新しい値と求めたもの();
    assert!(求めたもの.take層6への求めlist().is_empty());
    let 操作list = 求めたもの.take求める操作list();
    let [ファイルを映すパネルが求める操作::コマンドの適用 {
        ファイル: 宛先,
        コマンド: コマンド @ プレハブCommand::木(木Command::形をこのゲームオブジェクトだけのものにする { ゲームオブジェクト, 新しい形の識別子 }),
    }] = 操作list.as_slice() else {
        panic!("共有を外すコマンドが1つ必要");
    };
    assert_eq!((*宛先, *ゲームオブジェクト), (ファイル, 片方));
    let 開いている = 管理.findファイルmut(ファイル).unwrap().開いている編集ファイルmut::<プレハブ>();
    let 木 = 開いている.ファイル().木();
    let 鏡写しの形 = 木.findゲームオブジェクト(鏡写し).unwrap().find形のコンポーネントが指す形().unwrap();
    assert_ne!(旧形.形(), 鏡写しの形);
    開いている.try_applyコマンド(コマンド.clone()).unwrap();
    let 新しいパネル = 新しいパネル.with開いているファイルの管理に揃えた値(&管理);
    let 木の一覧 = 木の一覧.with開いているファイルの管理に揃えた値(&管理);
    assert!(表示される共有の文(&木の一覧, &管理).is_empty());
    assert!(モデル編集の描画材料::find共有の行(&新しいパネル, &新しいパネル.選び().findプレハブの映し方(&管理)).is_none());
    let 選んだ層 = 新しいパネル.選んだ層と一時状態().選んだ層().unwrap();
    assert_eq!((選んだ層.層(), 選んだ層.形().形()), (層.層(), *新しい形の識別子));
    assert_eq!(新しいパネル.選んだ骨と試しの姿勢().選んだ骨(), Some(骨の選択));
    assert_eq!(新しいパネル.選んだ骨と試しの姿勢().試しの姿勢(), &姿勢);
    let 欄 = 新しいパネル.シェイプキーの欄();
    assert_eq!(欄.選んだシェイプキー(), Some(選んだシェイプキー::from形とシェイプキー(選んだ層.形(), シェイプキー)));
    assert_eq!(欄.名前の下書き(), パネル.シェイプキーの欄().名前の下書き());
    assert_eq!(欄.比べ方(), パネル.シェイプキーの欄().比べ方());

    assert!(管理.findファイルmut(ファイル).unwrap().取り消す());
    let 木の一覧 = 木の一覧.with開いているファイルの管理に揃えた値(&管理);
    assert_eq!(表示される共有の文(&木の一覧, &管理).len(), 2);
}

fn 表示される共有の文(パネル: &木の一覧のパネル, 管理: &開いているファイルの管理) -> Vec<(blitz_prefab_editing_core::ゲームオブジェクトの識別子, String)> {
    木の一覧の描画材料::fromパネルと開いているファイルの管理(パネル, 管理)
        .プレハブの材料.unwrap().行list.iter().filter_map(|行| Some((行.識別子, 行.find共有の数の表示()?))).collect()
}

fn 共有する三角形のglb() -> Vec<u8> {
    let json = br#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0,1,2]}],"nodes":[{"mesh":0},{"mesh":0},{"mesh":0,"scale":[-1,1,1]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"bufferViews":[{"buffer":0,"byteLength":36}],"buffers":[{"byteLength":36}]}"#;
    let jsonの長さ = u32::try_from(json.len()).unwrap().next_multiple_of(4);
    let mut glb = b"glTF".to_vec();
    glb.extend(2_u32.to_le_bytes());
    glb.extend((28 + jsonの長さ + 36).to_le_bytes());
    glb.extend(jsonの長さ.to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(json);
    glb.resize(20 + usize::try_from(jsonの長さ).unwrap(), b' ');
    glb.extend(36_u32.to_le_bytes());
    glb.extend(b"BIN\0");
    glb.extend([0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].into_iter().flat_map(f32::to_le_bytes));
    glb
}
