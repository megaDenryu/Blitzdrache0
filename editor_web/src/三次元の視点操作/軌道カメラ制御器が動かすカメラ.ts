// 軌道カメラ制御器がカメラに対して行う操作だけを並べた型。制御器は位置と注視点を書き込むだけであり、
// SengenThree の透視カメラはこの型を構造的に満たす。テストでは位置を記録する偽物を代わりに渡せる。
export interface 軌道カメラ制御器が動かすカメラ {
    位置を設定する(x: number, y: number, z: number): void
    注視点を設定する(x: number, y: number, z: number): void
}
