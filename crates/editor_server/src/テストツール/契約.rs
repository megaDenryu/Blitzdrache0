//! @explain @purpose @contract @coupled 契約の種類の回帰テスト。生産側と消費側が別の場所にある約束のうち、型と静的な検査で表せないものを守る。

#[cfg(feature = "typescript")]
#[path = "契約/契約の鮮度.rs"]
mod 契約の鮮度;
#[path = "契約/建物外形カタログ.rs"]
mod 建物外形カタログ;
#[path = "契約/旧版の家屋の移行先.rs"]
mod 旧版の家屋の移行先;
#[cfg(feature = "typescript")]
#[path = "契約/楽曲の値の範囲.rs"]
mod 楽曲の値の範囲;
#[path = "契約/見下ろし図の操作のタグ.rs"]
mod 見下ろし図の操作のタグ;
