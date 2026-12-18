//! @explain @contract 固定の骨格: 配置の種で姿を変えない建物の組み立てだけを受ける境界。
//! 抽選用の部品の型はこの内側でだけ組む。根と継いだ骨格のどちらの壁にも、外面の飾りにも、継ぎ足しにも、候補を1つしか渡せない。
//! 何も付けない指定も候補1つである。壁の枚数や継ぐ段の数は候補数とは別であり、制約しない。

use blitz_assembly::{
    はめ口の指定, はめ口へ入れるもの, 一間四方の骨格の規則, 壁の外面の飾り, 壁の外面の飾りの指定, 接合点名, 法線方向のずらし, 組み立て規則, 継ぎ足しの指定, 部品ID, 骨格へ張る床, 骨格へ継ぎ足すもの
};

use super::骨格方式の規則の材料::check接合点名;

pub(super) struct 固定のはめ口(はめ口の指定);
pub(super) struct 固定の継ぎ足し(継ぎ足しの指定);
pub(super) struct 固定の骨格(一間四方の骨格の規則);

fn 候補を一つだけ<候補>(指定: [候補; 1]) -> Vec<候補> {
    Vec::from(指定)
}

impl 固定のはめ口 {
    pub(super) fn try_壁をはめる(はめ口: 接合点名, 部品: 部品ID, ずらし: 法線方向のずらし, 飾り: 壁の外面の飾り) -> Result<Self, String> {
        let 外面の飾り = 壁の外面の飾りの指定::try_new(check接合点名("外面の飾り取付")?, 候補を一つだけ([飾り])).map_err(|理由| 理由.to_string())?;
        let 壁 = はめ口へ入れるもの::壁をはめる {
            部品,
            外枠: check接合点名("壁の外枠")?,
            法線方向のずらし: ずらし,
            外面の飾り,
        };
        はめ口の指定::try_new(はめ口, 候補を一つだけ([壁])).map(Self).map_err(|理由| 理由.to_string())
    }
}

impl 固定の継ぎ足し {
    pub(super) fn try_骨格を継ぐ(親: 接合点名, 自分の接合点: 接合点名, 床: 骨格へ張る床, 壁: Vec<固定のはめ口>) -> Result<Self, String> {
        let 次 = 骨格へ継ぎ足すもの::骨格を継ぐ {
            自分の接合点,
            床,
            はめ口一覧: 壁.into_iter().map(|壁| 壁.0).collect(),
        };
        継ぎ足しの指定::try_new(親, 候補を一つだけ([次])).map(Self).map_err(|理由| 理由.to_string())
    }

    pub(super) fn try_屋根を載せる(部品: 部品ID) -> Result<Self, String> {
        let 屋根 = 骨格へ継ぎ足すもの::屋根を載せる {
            部品, 下面: check接合点名("屋根の下面")?
        };
        継ぎ足しの指定::try_new(check接合点名("骨格の上面")?, 候補を一つだけ([屋根])).map(Self).map_err(|理由| 理由.to_string())
    }
}

impl 固定の骨格 {
    pub(super) fn new(骨格: 部品ID, 床: 骨格へ張る床, 壁: Vec<固定のはめ口>, 継ぎ足し: Vec<固定の継ぎ足し>) -> Self {
        Self(一間四方の骨格の規則::new(骨格, 床, 壁.into_iter().map(|壁| 壁.0).collect(), 継ぎ足し.into_iter().map(|段| 段.0).collect()))
    }

    pub(super) fn into組み立て規則(self) -> 組み立て規則 {
        組み立て規則::一間四方の骨格(self.0)
    }
}
