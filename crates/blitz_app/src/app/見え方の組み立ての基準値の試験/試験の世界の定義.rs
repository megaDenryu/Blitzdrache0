//! 試験が起動する6つの世界。担当するのは、世界ごとの起動引数と、カタログを読んだときに世界級の遠景が見つかるかを答えることだけである。
//!
//! 6つを選んだのは、見え方の方式の組の名前の付いた既定値の4つと、多段設定を世界ごとに変える2つの経路をすべて通すためである。
//! 地形の世界と空の無い世界は`地形の世界`と`空の無い世界`を、大規模世界は`時間再構成を使わない地形の世界`と距離区分の差し替えを、
//! 2つの検収世界は`cascade_policy`の世界ごとの最大影距離を、間接照明の検収世界は`間接照明の検収世界`を通す。
//! 大規模世界の遠景はカタログを読まない試験では見つからないため、遠景が見つかったときの起動の経路をここで指定する。

#[derive(Clone, Copy)]
pub(super) enum 試験の世界 {
    地形の世界,               // terrain_origin
    大規模世界,               // terrain_fox_tour を8km四方の大規模世界のアセットで起動したとき
    空の無い世界,             // quad
    植生の検収世界,           // vegetation_cull。最大影距離を120メートルへ縮める
    両視錐台外の群の検収世界, // instance_all_culled。最大影距離を20メートルへ縮める
    間接照明の検収世界,       // indirect_probe
}

impl 試験の世界 {
    pub(super) const 一覧: [Self; 6] = [Self::地形の世界, Self::大規模世界, Self::空の無い世界, Self::植生の検収世界, Self::両視錐台外の群の検収世界, Self::間接照明の検収世界];

    pub(super) fn 名前(self) -> &'static str {
        match self {
            Self::地形の世界 => "地形の世界",
            Self::大規模世界 => "大規模世界",
            Self::空の無い世界 => "空の無い世界",
            Self::植生の検収世界 => "植生の検収世界",
            Self::両視錐台外の群の検収世界 => "両視錐台外の群の検収世界",
            Self::間接照明の検収世界 => "間接照明の検収世界",
        }
    }

    /// 時刻を日の出の頃に置き、時間を速めるのは、数描画の間に太陽の高さが変わり、ライティングと空と露出が描画ごとに違う値になるようにするためである。
    pub(super) fn 起動引数(self) -> Vec<String> {
        let シーン名 = match self {
            Self::地形の世界 => "terrain_origin",
            Self::大規模世界 => "terrain_fox_tour",
            Self::空の無い世界 => "quad",
            Self::植生の検収世界 => "vegetation_cull",
            Self::両視錐台外の群の検収世界 => "instance_all_culled",
            Self::間接照明の検収世界 => "indirect_probe",
        };
        ["--scene", シーン名, "--time-of-day", "21600", "--time-scale", "3600"].iter().map(|語| (*語).to_string()).collect()
    }

    pub(super) fn 世界級の遠景があるか(self) -> bool {
        match self {
            Self::大規模世界 => true,
            Self::地形の世界 | Self::空の無い世界 | Self::植生の検収世界 | Self::両視錐台外の群の検収世界 | Self::間接照明の検収世界 => false,
        }
    }
}
