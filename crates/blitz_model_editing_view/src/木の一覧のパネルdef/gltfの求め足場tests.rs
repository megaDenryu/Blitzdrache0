//! 木の一覧の押下が返した取り込み先と、選んだ glTF から組むコマンドの足場テスト。
#![allow(clippy::unwrap_used)]

#[path = "gltfの求め足場tests/準備.rs"]
mod 準備;

use blitz_editor_view::{ファイルを映すパネルの値, ファイルを映すパネルの変更};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ, プレハブCommand, 兄弟の中の添字, 持ち込む先};

use self::準備::一時フォルダー;
use super::木の一覧のパネル;
use super::木の一覧のパネルの変更def::木の一覧のパネルの変更;
use super::木の一覧の押下def::木の一覧の押下;
use super::足す基準def::足す基準;
use super::足す項目def::足す項目;
use crate::{try_選んだgltfファイルの取り込みを組む, 木の一覧のパネルの層6への求め, 選んだglTFファイルの取り込みError};

#[test]
fn gltfの右クリックの求めを取り込みコマンドにする() {
    let 一時 = 一時フォルダー::作る("求め");
    let (mut 管理, ファイル) = 一時.プレハブを開く();
    let 木の根 = ゲームオブジェクトの識別子::根;
    let 開いている = 管理.findファイルmut(ファイル).unwrap().開いている編集ファイルmut::<プレハブ>();
    let プレハブ = 開いている.ファイル();
    let 最初の子 = プレハブ.木().find子list(木の根).unwrap()[0];
    let 次の子 = プレハブ.木().次に発行する識別子();
    let 足す = 足す項目::整理用.try_calc足すコマンド((木の根, 兄弟の中の添字::from添字(1)), プレハブ).unwrap();
    開いている.try_applyコマンド(プレハブCommand::木(足す)).unwrap();

    let パネル = 木の一覧のパネル::default().with映すファイル(ファイル).with選び(ファイル, Some(次の子), &管理).with開いているファイルの管理に揃えた値(&管理);
    let 変更 = ファイルを映すパネルの変更::from変更(木の一覧のパネルの変更::ボタンを押した {
        ファイル,
        押下: 木の一覧の押下::取り込むglTFを選ぶ(足す基準::右クリックした行(最初の子)),
    });
    let (新しい値, mut 求めたもの) = パネル.apply変更(&変更, &管理).into新しい値と求めたもの();
    assert_eq!(新しい値, パネル);
    assert!(求めたもの.take求める操作list().is_empty());
    assert!(求めたもの.take選びを替える要求list().is_empty());
    let 求めlist = 求めたもの.take層6への求めlist();
    let [木の一覧のパネルの層6への求め::取り込むglTFファイルを選んで取り込む { プレハブ: 宛先, 持ち込む先 }] = 求めlist.as_slice() else {
        panic!("ファイルを選んで取り込む求めが1件必要");
    };
    assert_eq!(*宛先, ファイル);
    assert_eq!(*持ち込む先, 持ち込む先::from親と位置(木の根, 兄弟の中の添字::from添字(1)));

    let gltf = 一時.読んだファイル("三角形.glb", 三角形のglb());
    let (コマンド, 完了の文, 根) = try_選んだgltfファイルの取り込みを組む(&管理, *宛先, *持ち込む先, &gltf).unwrap();
    assert!(完了の文.starts_with("「三角形」を取り込みました。"));
    let 開いている = 管理.findファイルmut(ファイル).unwrap().開いている編集ファイルmut::<プレハブ>();
    開いている.try_applyコマンド(コマンド).unwrap();
    let 木 = 開いている.ファイル().木();
    assert_eq!(木.find子list(木の根).unwrap(), &[最初の子, 根, 次の子]);
    assert_eq!(木.find子list(根).unwrap().len(), 1);

    let 壊れたファイル = 一時.読んだファイル("壊れた.gltf", b"x".to_vec());
    assert!(matches!(
        try_選んだgltfファイルの取り込みを組む(&管理, *宛先, *持ち込む先, &壊れたファイル),
        Err(選んだglTFファイルの取り込みError::シーン(_)),
    ));
}

fn 三角形のglb() -> Vec<u8> {
    let json = br#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"bufferViews":[{"buffer":0,"byteLength":36}],"buffers":[{"byteLength":36}]}"#;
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
