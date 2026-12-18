//! @explain @see 木の組み方: フォルダーとファイルの平らな列から、開閉と絞り込みに応じて今見えている行を、上から順に作る。
//! 同じフォルダーの下では、フォルダーを先に、ファイルを後に、名前の順で並べる。空のフォルダーも出る。絞り込んでいるあいだは、位置に文字を含むファイルとその親のフォルダーを、開閉に関係なく開いて出し、当たるファイルを持たないフォルダーは出さない。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md` の 2.19。

use std::collections::{BTreeMap, BTreeSet};

use blitz_editor_core::プロジェクトフォルダーの中のフォルダーの位置;

use super::名前の並び順def::名前を比べる;
use super::木に出すファイルdef::木に出すファイル;
use super::木の行def::木の行;

/// @explain 木の組み方とは、フォルダーの列とファイルの列と、開いているフォルダーの表記の集まりと、絞り込みの文字から、見えている行を作る手続きの入力のことである。
pub struct 木の組み方<'入力> {
    フォルダーlist: &'入力 [プロジェクトフォルダーの中のフォルダーの位置],
    ファイルlist: &'入力 [木に出すファイル],
    開いているフォルダーset: &'入力 BTreeSet<String>,
    絞り込み: &'入力 str,
}

// @explain 同じフォルダーの下の子1つ。フォルダーかファイルかと、その列の中の添字を持つ。
#[derive(Clone, Copy)]
enum 子 {
    フォルダー(usize),
    ファイル(usize),
}

impl<'入力> 木の組み方<'入力> {
    pub fn new(
        フォルダーlist: &'入力 [プロジェクトフォルダーの中のフォルダーの位置], ファイルlist: &'入力 [木に出すファイル], 開いているフォルダーset: &'入力 BTreeSet<String>, 絞り込み: &'入力 str
    ) -> Self {
        Self {
            フォルダーlist,
            ファイルlist,
            開いているフォルダーset,
            絞り込み,
        }
    }

    /// @explain 今見えている行を、上から順に作る。
    pub fn 見えている行list(&self) -> Vec<木の行> {
        let 絞り込んでいるか = !self.絞り込み.is_empty();
        let 絞り込みの小文字 = self.絞り込み.to_lowercase();
        let 見えるファイルset: BTreeSet<usize> = (0..self.ファイルlist.len())
            .filter(|添字| !絞り込んでいるか || self.ファイルlist[*添字].位置().to斜線で区切った表記().to_lowercase().contains(&絞り込みの小文字))
            .collect();
        let 見えるフォルダーset = self.見えるフォルダーを選ぶ(絞り込んでいるか, &見えるファイルset);
        let 子map = self.子mapを作る(&見えるフォルダーset, &見えるファイルset);
        let mut 行list = Vec::new();
        self.行を足す("", 0, &子map, 絞り込んでいるか, &mut 行list);
        行list
    }

    // @explain 見せるフォルダーの添字。絞り込んでいないなら全部、絞り込んでいるなら当たるファイルの親のフォルダーだけ。
    fn 見えるフォルダーを選ぶ(&self, 絞り込んでいるか: bool, 見えるファイルset: &BTreeSet<usize>) -> BTreeSet<usize> {
        if !絞り込んでいるか {
            return (0..self.フォルダーlist.len()).collect();
        }
        let 親の表記set: BTreeSet<String> = 見えるファイルset.iter().flat_map(|添字| 祖先の表記list(&self.ファイルlist[*添字].位置().to斜線で区切った表記())).collect();
        (0..self.フォルダーlist.len()).filter(|添字| 親の表記set.contains(&self.フォルダーlist[*添字].to斜線で区切った表記())).collect()
    }

    // @explain 親の表記ごとの子の列。根の親の表記は空文字である。
    fn 子mapを作る(&self, 見えるフォルダーset: &BTreeSet<usize>, 見えるファイルset: &BTreeSet<usize>) -> BTreeMap<String, Vec<子>> {
        let mut 子map: BTreeMap<String, Vec<子>> = BTreeMap::new();
        for 添字 in 見えるフォルダーset {
            子map.entry(親の表記(&self.フォルダーlist[*添字].to斜線で区切った表記())).or_default().push(子::フォルダー(*添字));
        }
        for 添字 in 見えるファイルset {
            子map.entry(親の表記(&self.ファイルlist[*添字].位置().to斜線で区切った表記())).or_default().push(子::ファイル(*添字));
        }
        for 子list in 子map.values_mut() {
            子list.sort_by(|左, 右| self.子を比べる(*左, *右));
        }
        子map
    }

    // @explain フォルダーが先、同じ種類の中では名前の順。
    fn 子を比べる(&self, 左: 子, 右: 子) -> std::cmp::Ordering {
        let 左がフォルダーか = matches!(左, 子::フォルダー(_));
        let 右がフォルダーか = matches!(右, 子::フォルダー(_));
        右がフォルダーか.cmp(&左がフォルダーか).then_with(|| 名前を比べる(&self.子の名前(左), &self.子の名前(右)))
    }

    fn 子の名前(&self, 子: 子) -> String {
        match 子 {
            子::フォルダー(添字) => 最後の成分(&self.フォルダーlist[添字].to斜線で区切った表記()),
            子::ファイル(添字) => 最後の成分(&self.ファイルlist[添字].位置().to斜線で区切った表記()),
        }
    }

    // @explain 親の表記の子を順に足し、開いているフォルダーの子を続けて足す。絞り込んでいるあいだは、見えるフォルダーを全部開いているものとして足す。
    fn 行を足す(&self, 親の表記: &str, 深さ: usize, 子map: &BTreeMap<String, Vec<子>>, 絞り込んでいるか: bool, 行list: &mut Vec<木の行>) {
        let Some(子list) = 子map.get(親の表記) else {
            return;
        };
        for 子 in 子list {
            match *子 {
                子::フォルダー(添字) => {
                    let 位置 = self.フォルダーlist[添字].clone();
                    let 表記 = 位置.to斜線で区切った表記();
                    let 開いているか = 絞り込んでいるか || self.開いているフォルダーset.contains(&表記);
                    行list.push(木の行::フォルダー {
                        位置,
                        名前: 最後の成分(&表記),
                        深さ,
                        開いているか,
                    });
                    if 開いているか {
                        self.行を足す(&表記, 深さ + 1, 子map, 絞り込んでいるか, 行list);
                    }
                }
                子::ファイル(添字) => {
                    let ファイル = self.ファイルlist[添字].clone();
                    let 名前 = 最後の成分(&ファイル.位置().to斜線で区切った表記());
                    行list.push(木の行::ファイル { ファイル, 名前, 深さ });
                }
            }
        }
    }
}

// @explain 斜線で区切った表記の親の表記。直下の項目の親は空文字。
fn 親の表記(表記: &str) -> String {
    表記.rsplit_once('/').map_or_else(String::new, |(親, _)| 親.to_owned())
}

// @explain 斜線で区切った表記の最後の成分。
fn 最後の成分(表記: &str) -> String {
    表記.rsplit_once('/').map_or(表記, |(_, 名前)| 名前).to_owned()
}

// @explain 斜線で区切った表記の祖先のフォルダーの表記を、根に近い順に全部。
fn 祖先の表記list(表記: &str) -> Vec<String> {
    let 成分list: Vec<&str> = 表記.split('/').collect();
    (1..成分list.len()).map(|長さ| 成分list[..長さ].join("/")).collect()
}
