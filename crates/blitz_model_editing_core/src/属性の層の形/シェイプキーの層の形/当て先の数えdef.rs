//! 非零の変位の対応を数え、層の状態を決める。
use crate::層の状態;
use blitz_math::{ローカル, 変位};

#[derive(Debug, Default, Clone)]
pub(super) struct 当て先の数え {
    当てた変位の数: usize,
    当て先を失った変位の数: usize,
}

impl 当て先の数え {
    pub(super) fn add対応の数(&mut self, 元の変位list: &[変位<ローカル>], 対応済みかの列: impl Iterator<Item = bool>) {
        for (値, 対応済みか) in 元の変位list.iter().zip(対応済みかの列) {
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
