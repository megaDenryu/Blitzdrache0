//! @contract @explain 走査したソース群の中の、分類の排他と網羅を検査する関数。排他の分類(同じ軸の組と、軸をまたぐ1つの組)を同じ型が同時に名乗っていないことと、
//! 下位の分類で分ける上位の分類を名乗る型が下位の分類のどれかを名乗っていることの2つであり、2つが揃って「下位の分類のちょうど1つを名乗る」を言う。
//! 排他の組は `排他の分類の組一覧` が持つ(2つの基底の契約の `M不変Data` と `M共有される不変Data`、`M不変Entity` と `M可変Entity`、`MParameter` と `MOptions`、`MRawInput` と `MNormalizedInput`、`MCommand` と `MCommandTuple`、軸をまたぐ `MCommandTuple` と `MParameter`)。
//! 上位と下位の組は `上位の分類と下位の分類の組一覧` が持つ(`MUninterpretedInput` を `MRawInput` と `MNormalizedInput` で、`MStateMachineCommandInput` を `MCommand` と `MCommandTuple` で分ける)。
//! どちらも型の同一性(推定したモジュールパス + 型名)で実装を集めて突き合わせる。排他は両方にある型を後の方の実装の行で、網羅は下位のどれにも無い型を上位の実装の行で違反にする。

use std::collections::{HashMap, HashSet};

use super::super::violation::違反;
use super::型の同一性def::型の同一性;
use super::設計解釈マーカーの一覧::設計解釈マーカー;
use super::設計解釈マーカーの実装def::設計解釈マーカーの実装;
use super::走査したソース群def::走査したソース群;

/// @contract 排他の分類の組。同じ型が組の両方を名乗ることは意味として同時に成り立たない。最初の組は2つの基底の契約であり(値を複製して渡すか、1つの実体を共有して読むか)、
/// 最後の組だけは軸をまたぐ(`MCommand` だけを並べた構造体は `MParameter` でなく `MCommandTuple` を名乗る)。
const 排他の分類の組一覧: [(設計解釈マーカー, 設計解釈マーカー); 6] = [
    (設計解釈マーカー::M不変Data, 設計解釈マーカー::M共有される不変Data),
    (設計解釈マーカー::M不変Entity, 設計解釈マーカー::M可変Entity),
    (設計解釈マーカー::MParameter, 設計解釈マーカー::MOptions),
    (設計解釈マーカー::MRawInput, 設計解釈マーカー::MNormalizedInput),
    (設計解釈マーカー::MCommand, 設計解釈マーカー::MCommandTuple),
    (設計解釈マーカー::MCommandTuple, 設計解釈マーカー::MParameter),
];

/// @contract 上位の分類と、それを分ける下位の分類の組。上位の分類を名乗る型は、組の下位の分類のどちらか1つもあわせて名乗る(両方を名乗らないことは `排他の分類の組一覧` が受け持つ)。
/// `MUninterpretedInput` を `MRawInput` と `MNormalizedInput` で、`MStateMachineCommandInput` を `MCommand`(選択肢を数え上げた列挙)と `MCommandTuple`(`MCommand` だけを名前付きのフィールドに並べた構造体)で分ける。
const 上位の分類と下位の分類の組一覧: [(設計解釈マーカー, [設計解釈マーカー; 2]); 2] = [
    (設計解釈マーカー::MUninterpretedInput, [設計解釈マーカー::MRawInput, 設計解釈マーカー::MNormalizedInput]),
    (設計解釈マーカー::MStateMachineCommandInput, [設計解釈マーカー::MCommand, 設計解釈マーカー::MCommandTuple]),
];

/// @contract 同じ型が排他の分類の組の両方を名乗っていないこと。不変と可変は意味として同時に成り立たず、必須の束と任意の束は引数オブジェクトの軸の排他の分類である。
/// `MCommand` だけを並べた構造体は、関数へ渡す必須入力の組(`MParameter`)でなく命令の組(`MCommandTuple`)を名乗る。
pub(super) fn find同時に名乗られた排他の分類の違反(ソース群: &走査したソース群) -> Vec<違反> {
    let mut 違反list = Vec::new();
    for (甲, 乙) in 排他の分類の組一覧 {
        let 甲のmap: HashMap<型の同一性, &設計解釈マーカーの実装> = ソース群.設計解釈マーカーの実装list(甲).iter().map(|型| (ソース群.型の同一性(型), 型)).collect();
        for 乙の型 in ソース群.設計解釈マーカーの実装list(乙) {
            if 甲のmap.contains_key(&ソース群.型の同一性(乙の型)) {
                違反list.push(乙の型.to違反(排他の違反の説明(甲)));
            }
        }
    }
    違反list
}

/// @contract 下位の分類で分ける上位の分類を名乗る型が、下位の分類のどれかを名乗っていること。`MUninterpretedInput` は出どころに固有の形の値か、出どころに依らない形へ整えた値かのどちらかであり、どちらでもない解釈前の入力は無い。
/// `MStateMachineCommandInput` は1つの選択(`MCommand`)か、`MCommand` だけを名前付きのフィールドに並べた構造体(`MCommandTuple`)のどちらかであり、どちらでもない命令は無い。
pub(super) fn find下位の分類を名乗らない上位の分類の違反(ソース群: &走査したソース群) -> Vec<違反> {
    let mut 違反list = Vec::new();
    for (上位, 下位一覧) in 上位の分類と下位の分類の組一覧 {
        let 下位を名乗る型set: HashSet<型の同一性> = 下位一覧.into_iter().flat_map(|下位| ソース群.設計解釈マーカーの実装list(下位)).map(|型| ソース群.型の同一性(型)).collect();
        for 上位の型 in ソース群.設計解釈マーカーの実装list(上位) {
            if !下位を名乗る型set.contains(&ソース群.型の同一性(上位の型)) {
                違反list.push(上位の型.to違反(網羅の違反の説明(下位一覧)));
            }
        }
    }
    違反list
}

fn 網羅の違反の説明(下位一覧: [設計解釈マーカー; 2]) -> String {
    let [甲, 乙] = 下位一覧;
    format!("は `{}` と `{}` のどちらも名乗っていない。この分類は下位の分類のどちらか1つを必ずあわせて名乗る", 甲.名前(), 乙.名前())
}

fn 排他の違反の説明(甲: 設計解釈マーカー) -> String {
    format!("は `{}` も名乗っている。排他の分類であり同時には成り立たないため、どちらか一方だけを名乗る({})", 甲.名前(), 排他の理由(甲))
}

fn 排他の理由(甲: 設計解釈マーカー) -> &'static str {
    match 甲 {
        設計解釈マーカー::M不変Data => "値を複製して渡す不変データと、複製せず1つの実体を共有して読む共有される不変データは、渡し方で分かれる2つの基底の契約であり、同じ値が両方の渡し方を名乗ることはできない",
        設計解釈マーカー::M不変Entity => "自己変更を禁じる不変エンティティと、同一性を保ったまま内部の状態を更新する可変エンティティは、意味として同時に成り立たない",
        設計解釈マーカー::MParameter => "必須入力の組と任意の設定の束は、関数境界の役割の軸の排他の分類である",
        設計解釈マーカー::MRawInput => "入力の出どころに固有の形のままの生入力と、出どころに依らない形へ整えた中間入力は、解釈前の入力の排他の分類である",
        設計解釈マーカー::MCommand => "選択肢を数え上げた列挙であるコマンドと、コマンドだけを名前付きのフィールドに並べた構造体である命令の組は、状態遷移が受け取る命令の排他の分類である",
        設計解釈マーカー::MCommandTuple => "軸をまたぐ排他である。命令の組は状態遷移のコマンドの位置へ入れる命令であり、必須入力の組(`MParameter`)はコマンドの位置へ入れない引数であるため、定義から同時には成り立たない",
        _ => "同じ軸の排他の分類である",
    }
}
