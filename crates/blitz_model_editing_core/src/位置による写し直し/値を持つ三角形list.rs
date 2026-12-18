//! @explain @contract 値を持つ三角形List: 写し直しに使う、角の値を持つ三角形を、足した順に1本に持つ列。三角形の通し番号は、この列の中の位置である。
//! 通し番号を作るのは三角形の列の型だけである(番号の型の生成メソッドは子のモジュールにあり、このモジュールと子のモジュールにしか見えない)。作り手(面の値補間)は面の角の位置と値を渡して三角形を足すだけで、番号を振らない。三角形そのものも番号を持たないので、番号と列の中の位置が食い違うことはない。
//! UV の写し直し(面の角の値補間)は、角の UV を値で持つ別の列 `UVの三角形List` を使う。その列も通し番号を作るので、子のモジュールに置く。

#[path = "値を持つ三角形list/uvの三角形def.rs"]
mod uvの三角形def;
#[path = "値を持つ三角形list/uvの三角形list.rs"]
mod uvの三角形list;
#[path = "値を持つ三角形list/三角形の並び順def.rs"]
mod 三角形の並び順def;
#[path = "値を持つ三角形list/三角形の通し番号def.rs"]
mod 三角形の通し番号def;
#[path = "値を持つ三角形list/値を持つ三角形def.rs"]
mod 値を持つ三角形def;

use std::ops::Range;

use blitz_math::{ローカル, 位置};

use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;
pub(super) use uvの三角形list::UVの三角形List;
pub(super) use 三角形の並び順def::三角形の並び順;
pub(super) use 三角形の通し番号def::三角形の通し番号;
use 値を持つ三角形def::値を持つ三角形;

/// @explain 値を持つ三角形Listとは、写し直しに使う、角の値を持つ三角形を、足した順に並べた列のことである。三角形の通し番号は、列の中の位置である。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 値を持つ三角形List<'a, 値> {
    三角形list: Vec<値を持つ三角形<'a, 値>>,
}

impl<'a, 値: 面の上で混ぜる値> 値を持つ三角形List<'a, 値> {
    // @explain 空の列を作る。見込み数は追加する三角形の数の見込みであり、列の初期容量にする。
    pub(super) fn from見込み数(見込み数: usize) -> Self {
        Self {
            三角形list: Vec::with_capacity(見込み数)
        }
    }

    // @explain @contract 面1つの角の位置と、同じ順の角の値から、最初の角を共有する扇形の三角形を作って末尾へ足し、足した三角形の通し番号の範囲を返す。面積がほぼ零の三角形は足さない。角が3つ未満なら何も足さない。
    // 前提: 角の値は角の位置と同じ数ある。
    pub(super) fn 面を扇形に分けて三角形を足す(&mut self, 角の位置list: &[位置<ローカル>], mut 角の値list: impl ExactSizeIterator<Item = &'a 値>) -> Range<usize> {
        assert!(角の位置list.len() == 角の値list.len(), "面の角の位置と角の値は同じ数である不変条件が破れている");
        let 最初の添字 = self.三角形list.len();
        if let (Some((最初の位置, 残りの位置list)), Some(最初の値)) = (角の位置list.split_first(), 角の値list.next()) {
            let mut 前の角: Option<(位置<ローカル>, &'a 値)> = None;
            for (位置, 値) in 残りの位置list.iter().zip(角の値list) {
                if let Some((前の位置, 前の値)) = 前の角
                    && let Some(三角形) = 値を持つ三角形::from角と値([*最初の位置, 前の位置, *位置], [最初の値, 前の値, 値])
                {
                    self.三角形list.push(三角形);
                }
                前の角 = Some((*位置, 値));
            }
        }
        最初の添字..self.三角形list.len()
    }

    // @explain 全部の三角形の通し番号を、列の順に取り出す。
    pub(super) fn iter通し番号(&self) -> impl Iterator<Item = 三角形の通し番号> {
        (0..self.三角形list.len()).map(三角形の通し番号::from添字)
    }

    // @explain 通し番号の三角形を囲む箱。
    pub(super) fn 三角形を囲む箱(&self, 番号: 三角形の通し番号) -> 座標軸に沿った箱 {
        self.三角形list[番号.添字()].範囲()
    }

    // @explain 指定した通し番号の三角形それぞれについて、対象の位置への最近点が今の最近点より優先するときだけ、最近点を書き換える。同じ距離なら通し番号の小さい三角形を採る。
    pub(super) fn find通し番号の三角形の最近点(&self, 番号list: impl IntoIterator<Item = 三角形の通し番号>, 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        for 番号 in 番号list {
            let 候補 = self.三角形list[番号.添字()].calc最近点(番号, 対象);
            if 最近点.as_ref().is_none_or(|最近点| 候補.他より優先するか(最近点)) {
                *最近点 = Some(候補);
            }
        }
    }
}
