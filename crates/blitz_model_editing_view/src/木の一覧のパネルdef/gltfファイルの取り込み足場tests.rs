//! 木の一覧の変更から取り込みを求め、ファイルを渡してプレハブへ当てる足場テスト。
#![allow(clippy::unwrap_used)]

#[path = "gltfファイルの取り込み足場tests/準備.rs"]
mod 準備;

use blitz_editor_view::{ファイルを映すパネルが求める操作, ファイルを映すパネルの値, ファイルを映すパネルの変更};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ, プレハブCommand};

use super::木の一覧のパネルの変更def::木の一覧のパネルの変更;
use super::木の一覧の押下def::木の一覧の押下;
use super::足す基準def::足す基準;
use self::準備::一時フォルダー;

#[test]
fn gltfの右クリックからの取り込みと取り消し() {
    let フォルダー = 一時フォルダー::作る("glb");
    let (mut 管理, ファイル) = フォルダー.プレハブを開く();
    let 根 = ゲームオブジェクトの識別子::根;
    let 最初の子 = 管理.開いているファイルlist().find型付きのファイル::<プレハブ>(ファイル).unwrap().ファイル().木().find子list(根).unwrap()[0];
    let 開いている = 管理.findファイルmut(ファイル).unwrap().開いている編集ファイルmut::<プレハブ>();
    let 次の子 = 開いている.ファイル().木().次に発行する識別子();
    let コマンド = super::足す項目def::足す項目::整理用
        .try_calc足すコマンド(足す基準::今の選び.calc足す親と位置(None, 開いている.ファイル().木()), 開いている.ファイル()).unwrap();
    開いている.try_applyコマンド(プレハブCommand::木(コマンド)).unwrap();

    let パネル = super::木の一覧のパネル::default().with映すファイル(ファイル).with選び(ファイル, Some(次の子), &管理);
    let 変更 = |基準| ファイルを映すパネルの変更::from変更(木の一覧のパネルの変更::ボタンを押した { ファイル, 押下: 木の一覧の押下::取り込むglTFを選ぶ(基準) });
    let (要求中, mut 求めたもの) = パネル.apply変更(&変更(足す基準::右クリックした行(最初の子)), &管理).into新しい値と求めたもの();
    assert!(matches!(求めたもの.take求める操作list().as_slice(), [ファイルを映すパネルが求める操作::取り込むglTFファイルを選んで読み込む { ファイル: 宛先 }] if *宛先 == ファイル));

    let キャンセル後 = 要求中.with開いているファイルの管理に揃えた値(&管理);
    assert_eq!(キャンセル後.取り込みの足す基準, 足す基準::今の選び);
    let (足すメニューからの要求, _) = キャンセル後.apply変更(&変更(足す基準::今の選び), &管理).into新しい値と求めたもの();
    assert_eq!(足すメニューからの要求.取り込みの足す基準, 足す基準::今の選び);

    let glb = フォルダー.読んだファイル("三角形.glb", 三角形のglb());
    let (取り込み後, mut 求めたもの) = 要求中.apply読み込んだgltfファイル(ファイル, &glb, &管理).into新しい値と求めたもの();
    assert_eq!(取り込み後.取り込みの足す基準, 足す基準::今の選び);
    let 要求 = 求めたもの.take選びを替える要求list().pop().unwrap();
    assert_eq!(要求.ファイル(), ファイル);
    let 取り込んだ根 = 要求.into新しい選び().unwrap();
    let 操作list = 求めたもの.take求める操作list();
    let [ファイルを映すパネルが求める操作::コマンドを適用して完了を知らせる { ファイル: 宛先, コマンド, 完了のお知らせの文 }] = 操作list.as_slice() else {
        panic!("完了を知らせる操作が1件必要");
    };
    assert_eq!(*宛先, ファイル);
    assert_eq!(完了のお知らせの文, "「三角形」を取り込みました。");

    let 開いている = 管理.findファイルmut(ファイル).unwrap().開いている編集ファイルmut::<プレハブ>();
    開いている.try_applyコマンド(コマンド.clone()).unwrap();
    assert_eq!(開いている.ファイル().木().find子list(根).unwrap(), &[最初の子, 取り込んだ根, 次の子]);
    assert_eq!(開いている.ファイル().木().find子list(取り込んだ根).unwrap().len(), 1);
    assert!(開いている.取り消す().is_some());
    assert_eq!(開いている.ファイル().木().find子list(根).unwrap(), &[最初の子, 次の子]);
}

#[test]
fn gltfの外部のバッファと画像の取り込みと壊れたファイルの拒否() {
    let フォルダー = 一時フォルダー::作る("gltf");
    let (管理, ファイル) = フォルダー.プレハブを開く();
    let パネル = super::木の一覧のパネル::default().with映すファイル(ファイル);
    let 参照付き = フォルダー.外部の参照を持つgltfを用意する(三角形の頂点());
    let (_, mut 求めたもの) = パネル.apply読み込んだgltfファイル(ファイル, &参照付き, &管理).into新しい値と求めたもの();
    assert!(matches!(求めたもの.take求める操作list().as_slice(), [ファイルを映すパネルが求める操作::コマンドを適用して完了を知らせる { .. }]));
    フォルダー.参照するバッファを消す();
    for バイト列 in [b"x".to_vec(), 参照付き.バイト列().to_vec()] {
        let 壊れたファイル = フォルダー.読んだファイル("壊れた.gltf", バイト列);
        let (_, mut 求めたもの) = パネル.apply読み込んだgltfファイル(ファイル, &壊れたファイル, &管理).into新しい値と求めたもの();
        assert!(matches!(求めたもの.take求める操作list().as_slice(), [ファイルを映すパネルが求める操作::入力の拒否 { できなかったこと, .. }] if できなかったこと == "glTF を取り込むこと"));
        assert!(求めたもの.take選びを替える要求list().is_empty());
    }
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
    glb.extend(三角形の頂点());
    glb
}

fn 三角形の頂点() -> Vec<u8> {
    [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].into_iter().flat_map(f32::to_le_bytes).collect()
}
