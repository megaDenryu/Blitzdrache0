//! 見える行と持ち主ごとの括弧を受け、開いている括弧を内側から閉じて行のノードを組む。
//! 括弧の持ち主が変わっても、共通する外側の括弧は開いたままにする。
//! 切り出しの根拠は、`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の条5(呼び出し連鎖の中の独立した工程)である。見える行と括弧を受け取り、パネルの状態を参照せずに行のノードの列を返す。

use std::collections::HashMap;

use blitz_editor_core::開いている編集ファイルの識別子;
use blitz_editor_view::ファイルを映すパネルの操作;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;
use sengen_egui::{ノード, 論理画素};

use super::型の範囲の括弧def::型の範囲の括弧;
use super::木の一覧の行def::木の一覧の行;
use super::木の一覧の行の木::{find行の前の差し込み先, 行を組む};

// 描画1回分のノードを順に足す途中の値であり、設計解釈マーカーを付けない。
struct 開いている括弧<'a> {
    持ち主: ゲームオブジェクトの識別子,
    括弧: &'a 型の範囲の括弧,
    ノードlist: Vec<ノード<ファイルを映すパネルの操作>>,
}

/// 行が共有する外側の括弧を残し、差し込み先の枠と次の行を先行順に組む。
pub(super) fn 括弧を付けて行を組む(
    ファイル: 開いている編集ファイルの識別子,
    行list: &[木の一覧の行],
    括弧map: &HashMap<ゲームオブジェクトの識別子, 型の範囲の括弧>,
    幅: 論理画素,
    足せるか: bool,
) -> Vec<ノード<ファイルを映すパネルの操作>> {
    let mut 外のノードlist = Vec::new();
    let mut 開いた括弧list: Vec<開いている括弧<'_>> = Vec::new();
    for 行 in 行list {
        let 外側からの持ち主list = 行.括弧の持ち主list.iter().rev();
        let 共通の括弧の本数 = 開いた括弧list.iter().zip(外側からの持ち主list.clone()).take_while(|(開いた, 持ち主)| 開いた.持ち主 == **持ち主).count();
        let 閉じた括弧 = take閉じた括弧(&mut 開いた括弧list, 共通の括弧の本数);
        let 差し込み先の幅 = 型の範囲の括弧::calc行幅(幅, 共通の括弧の本数);
        let 差し込み先 = find行の前の差し込み先(ファイル, 行, 差し込み先の幅);
        let ノードの追加先 = 開いた括弧list.last_mut().map_or(&mut 外のノードlist, |内側| &mut 内側.ノードlist);
        ノードの追加先.extend(閉じた括弧);
        ノードの追加先.extend(差し込み先);

        for &持ち主 in 外側からの持ち主list.skip(共通の括弧の本数) {
            let Some(括弧) = 括弧map.get(&持ち主) else {
                panic!("見える行を囲む括弧の持ち主は自分か祖先であるため、描画材料に括弧があるはずである。持ち主: {持ち主:?}");
            };
            開いた括弧list.push(開いている括弧 { 持ち主, 括弧, ノードlist: Vec::new() });
        }
        let 行幅 = 型の範囲の括弧::calc行幅(幅, 開いた括弧list.len());
        let 字下げ = 型の範囲の括弧::calc行の字下げ(行.字下げ, 開いた括弧list.len());
        if let Some(内側) = 開いた括弧list.last_mut() {
            内側.ノードlist.push(行を組む(ファイル, 行, 行幅, 字下げ, Some(内側.括弧), 足せるか));
        } else {
            外のノードlist.push(行を組む(ファイル, 行, 行幅, 字下げ, None, 足せるか));
        }
    }
    外のノードlist.extend(take閉じた括弧(&mut 開いた括弧list, 0));
    外のノードlist
}

// 残す数を超えて開いている括弧を内側から順に閉じて1つのノードにまとめ、取り出して返す。
fn take閉じた括弧(開いた括弧list: &mut Vec<開いている括弧<'_>>, 残す数: usize) -> Option<ノード<ファイルを映すパネルの操作>> {
    開いた括弧list.drain(残す数..).rev().fold(None, |内側, mut 外側| {
        外側.ノードlist.extend(内側);
        Some(外側.括弧.行を囲む(外側.ノードlist))
    })
}
