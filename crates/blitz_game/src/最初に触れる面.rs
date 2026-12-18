//! @explain 掃引した形が最初に触れる面。掃引の答えの値の軸であり、何にも触れない選択肢と、接触を持つ選択肢の2つである。

use blitz_design::MResult;

use crate::接触::掃引の接触;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 掃引が最初に触れる面 {
    何にも触れない,     // 変位の全体を動いても世界の形に触れなかった
    触れる(掃引の接触), // 変位の途中(または動く前)で世界の形に触れた
}

impl MResult for 掃引が最初に触れる面 {}
