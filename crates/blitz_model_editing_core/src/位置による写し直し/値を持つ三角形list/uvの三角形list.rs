//! @explain @purpose UVの三角形List: UV の写し直し(面の角の値補間)が使う、角の UV を値で持つ三角形を、足した順に1本の列へまとめて持つ型。三角形の通し番号は、この列の中の位置である。
//! 値を持つ三角形List(面の値補間が使う。角の値を借りる)と別の型にしたのは、面の値補間が通る三角形の作り方と探し方を1行も変えずに、UV の索引を借用無しで持つためである。通し番号を作れるのは三角形の列の型だけなので、値を持つ三角形Listの子のモジュールに置く。

use std::ops::Range;

use blitz_math::{ローカル, 位置};

use super::super::座標軸に沿った箱def::座標軸に沿った箱;
use super::super::最近点の距離と重心座標def::最近点の距離と重心座標;
use super::super::距離の2乗def::距離の2乗;
use super::uvの三角形def::UVの三角形;
use super::{三角形の並び順, 三角形の通し番号};
use crate::面の角のUV;

/// @explain @contract UVの三角形Listとは、UV の写し直しに使う、角の UV を値で持つ三角形を、足した順に並べた列のことである。三角形の通し番号は、列の中の位置である。
/// 作るあいだだけ三角形を足し、索引(面の角の値補間)ができた後は変えない。
#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct UVの三角形List {
    三角形list: Vec<UVの三角形>,
}

impl UVの三角形List {
    // @explain 空の列を作る。見込み数は足す三角形の数の見込みであり、列の初期容量にする。
    pub(in super::super) fn from見込み数(見込み数: usize) -> Self {
        Self {
            三角形list: Vec::with_capacity(見込み数)
        }
    }

    // @explain @contract @coupled 元の面1つの角の位置と、同じ順の角の UV から、最初の角を共有する扇形の三角形を作って末尾へ足し、足した三角形の通し番号の範囲を返す。面積がほぼ零の三角形は足さない。角が3つ未満なら何も足さない。
    // 扇の分け方は `値を持つ三角形List::面を扇形に分けて三角形を足す` と同じである。三角形の並び順における面の中の順では、足さなかった三角形も数える。
    // 前提: 角の UV は角の位置と同じ数ある。
    pub(in super::super) fn 元の面を扇形に分けて三角形を足す(&mut self, 元の面の添字: usize, 角の位置list: &[位置<ローカル>], 角のuvlist: &[面の角のUV]) -> Range<usize> {
        assert!(角の位置list.len() == 角のuvlist.len(), "面の角の位置と角の UV は同じ数である不変条件が破れている");
        let 最初の添字 = self.三角形list.len();
        for 次の角 in 2..角の位置list.len() {
            let 前の角 = 次の角 - 1;
            let 並び順 = 三角形の並び順::from元の面の添字と面の中の順(元の面の添字, 次の角 - 2);
            let 角list = [角の位置list[0], 角の位置list[前の角], 角の位置list[次の角]];
            if let Some(三角形) = UVの三角形::from並び順と角(並び順, 角list, [角のuvlist[0], 角のuvlist[前の角], 角のuvlist[次の角]]) {
                self.三角形list.push(三角形);
            }
        }
        最初の添字..self.三角形list.len()
    }

    // @explain 全部の三角形の通し番号を、列の順に取り出す。
    pub(in super::super) fn iter通し番号(&self) -> impl Iterator<Item = 三角形の通し番号> {
        (0..self.三角形list.len()).map(三角形の通し番号::from添字)
    }

    // @explain 通し番号の三角形を囲む箱。
    pub(in super::super) fn 三角形を囲む箱(&self, 番号: 三角形の通し番号) -> 座標軸に沿った箱 {
        self.三角形list[番号.添字()].範囲()
    }

    // @explain 通し番号の三角形の並び順。
    pub(in super::super) fn 三角形の並び順(&self, 番号: 三角形の通し番号) -> 三角形の並び順 {
        self.三角形list[番号.添字()].並び順()
    }

    // @explain 通し番号の三角形のうち、対象の位置に一番近い点までの距離の2乗。
    pub(in super::super) fn calc三角形までの距離の2乗(&self, 番号: 三角形の通し番号, 対象: 位置<ローカル>) -> 距離の2乗 {
        self.三角形list[番号.添字()].calc最近点(対象).距離の2乗()
    }

    // @explain 三角形を足すメソッドが返した通し番号の範囲の三角形のうち、対象の位置に一番近い点の重心座標で、角の UV を混ぜた UV。同じ距離なら通し番号の小さい三角形を採る。範囲が空なら None を返す。
    pub(in super::super) fn find通し番号の範囲の最近点のuv(&self, 範囲: Range<usize>, 対象: 位置<ローカル>) -> Option<面の角のUV> {
        let mut 最近点: Option<(&UVの三角形, 最近点の距離と重心座標)> = None;
        for 三角形 in &self.三角形list[範囲] {
            let 候補 = 三角形.calc最近点(対象);
            let 今より近いか = match &最近点 {
                Some((_, 今の最近点)) => 候補.距離の2乗() < 今の最近点.距離の2乗(),
                None => true,
            };
            if 今より近いか {
                最近点 = Some((三角形, 候補));
            }
        }
        最近点.map(|(三角形, 候補)| 三角形.calc最近点のuv(&候補))
    }
}
