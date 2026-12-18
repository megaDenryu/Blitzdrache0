//! @explain 非零の変位の対応を集計し、層の状態を決める。
use super::変位の写し直しdef::変位の写し直し;
use super::編集時の控え;
use crate::層の状態;
use blitz_math::{ローカル, 変位};

#[derive(Debug, Default, Clone)]
pub(super) struct 当て先の集計 {
    当てた変位の数: usize,
    当て先を失った変位の数: usize,
}

impl 当て先の集計 {
    // @explain @coupled 控えの零でない変位を、入力への写し直しで当て先を持つか失ったかに分けて数える。層の合成と、ドラッグ中の事前計算が同じこのメソッドで数える。
    pub(super) fn add控え(&mut self, 控え: &編集時の控え, 写し直し: &変位の写し直し) {
        match 写し直し {
            変位の写し直し::同じ形 => self.add対応の数(控え.変位list(), std::iter::repeat(true)),
            変位の写し直し::写し直す(対応) => self.add対応の数(控え.変位list(), 対応.iter対応済みか()),
        }
    }

    // @explain @contract 当て先を持つ零でない変位の数を足す。入力の全頂点順に写した変位は、全部が当て先を持つ。
    pub(super) fn add当てた変位の数(&mut self, 数: usize) {
        self.当てた変位の数 += 数;
    }

    fn add対応の数(&mut self, 元の変位list: &[変位<ローカル>], 対応済みかiter: impl Iterator<Item = bool>) {
        for (値, 対応済みか) in 元の変位list.iter().zip(対応済みかiter) {
            if *値 != 変位::零() {
                if 対応済みか {
                    self.当てた変位の数 += 1;
                } else {
                    self.当て先を失った変位の数 += 1;
                }
            }
        }
    }

    pub(super) fn calc層の状態(&self) -> 層の状態 {
        if self.当て先を失った変位の数 == 0 {
            層の状態::当てた
        } else if self.当てた変位の数 == 0 {
            層の状態::当て先の全部を失った
        } else {
            層の状態::当て先の一部を失った
        }
    }
}
