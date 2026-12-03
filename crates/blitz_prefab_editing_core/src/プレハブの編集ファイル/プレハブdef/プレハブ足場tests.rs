// 足場テスト: 新しいプレハブの形・木のコマンドの適用と取り消しとやり直し・保存して読む往復を動かして見る。見終えたら消す。
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use blitz_editor_core::{保存できるファイル, 編集できるファイル};
use blitz_model_editing_core::形;

use crate::*;

fn 当てる(プレハブ: プレハブ, コマンド: &プレハブCommand) -> (プレハブ, プレハブの書き換え) {
    let 確かめた = プレハブ.checkコマンド(コマンド).unwrap();
    let (後, 材料, ()) = プレハブ.apply確かめた適用(確かめた).分解する();
    (後, 材料)
}

fn 名前(文字列: &str) -> ゲームオブジェクトの名前 {
    ゲームオブジェクトの名前::try_from文字列(文字列).unwrap()
}

#[test]
fn 新しいプレハブは根の下に箱の形を持つゲームオブジェクトを1つ持つ() {
    let p = プレハブ::from箱だけの形を持つゲームオブジェクト(アセットの識別子::new());
    let 子 = p.木().find子list(ゲームオブジェクトの識別子::根).unwrap().to_vec();
    assert_eq!(子.len(), 1);
    assert!(p.findゲームオブジェクトの映している形(子[0]).is_some());
    assert_eq!(p.形map().iter().count(), 1);
}

#[test]
fn 木のコマンドは取り消しとやり直しで同じ結果になり保存して読むと同じになる() {
    let p0 = プレハブ::from箱だけの形を持つゲームオブジェクト(アセットの識別子::new());
    let 箱 = ゲームオブジェクトの識別子::from番号(1);
    let 次 = p0.木().次に発行する識別子();
    let 次の形 = p0.形map().次に発行する識別子();
    let 作る = プレハブCommand::木(木Command::ゲームオブジェクトを作る {
        親: 箱,
        位置: 兄弟の中の添字::from添字(0),
        識別子: 次,
        中身: 作るゲームオブジェクト::Transform付き {
            名前: 名前("脚"),
            ローカル変換: ローカル変換::default(),
            コンポーネントlist: vec![付けるコンポーネント::新しい形(新しい形::from識別子と名前と形(次の形, 形の名前::try_from文字列("脚").unwrap(), Arc::new(共有される形::from形(形::default()))))],
        },
    });
    let (p1, 材料1) = 当てる(p0.clone(), &作る);
    let 複製 = プレハブCommand::木(木Command::部分木を複製する {
        ゲームオブジェクト: 箱,
        ゲームオブジェクトの識別子の始まり: p1.木().次に発行する識別子(),
        形の識別子の始まり: p1.形map().次に発行する識別子(),
    });
    let (p2, 材料2) = 当てる(p1.clone(), &複製);
    assert_eq!(p2.木().ノードの数(), 5);
    assert_eq!(p2.形map().iter().count(), 4);
    let 付け替え = プレハブCommand::木(木Command::親を付け替える {
        ゲームオブジェクト: 次,
        新しい親: ゲームオブジェクトの識別子::根,
        位置: 兄弟の中の添字::from添字(0),
        ローカル変換: 付け替えた後のローカル変換::今のまま,
    });
    let (p3, 材料3) = 当てる(p2.clone(), &付け替え);
    let 閉路 = プレハブCommand::木(木Command::親を付け替える { ゲームオブジェクト: 箱, 新しい親: 箱, 位置: 兄弟の中の添字::from添字(0), ローカル変換: 付け替えた後のローカル変換::今のまま });
    assert!(p3.checkコマンド(&閉路).is_err());
    let 消す = プレハブCommand::木(木Command::部分木を消す { ゲームオブジェクト: 箱 });
    let (p4, 材料4) = 当てる(p3.clone(), &消す);
    assert_eq!(p4.形map().iter().count(), 3);
    // 取り消し
    let q3 = p4.clone().apply取り消しの材料(材料4).分解する().0;
    assert_eq!(q3, p3);
    let q2 = q3.apply取り消しの材料(材料3).分解する().0;
    assert_eq!(q2, p2);
    let q1 = q2.apply取り消しの材料(材料2).分解する().0;
    assert_eq!(q1.木().ノードの数(), p1.木().ノードの数());
    let q0 = q1.apply取り消しの材料(材料1).分解する().0;
    assert_eq!(q0.木().calc先行順の識別子list(), p0.木().calc先行順の識別子list());
    assert_eq!(q0.形map().iter().count(), 1);
    assert_eq!(q0.木().次に発行する識別子(), p1.木().次に発行する識別子());
    // やり直し
    let (r1, _) = 当てる(q0, &作る);
    let (r2, _) = 当てる(r1, &複製);
    assert_eq!(r2, p2);
    // 保存して読む
    let 内容 = p3.to保存の内容();
    let 読んだ = プレハブ::try_from保存の内容(&内容).unwrap();
    assert_eq!(読んだ, p3);
    let 内容2 = p4.to保存の内容();
    assert_eq!(プレハブ::try_from保存の内容(&内容2).unwrap(), p4);
}
