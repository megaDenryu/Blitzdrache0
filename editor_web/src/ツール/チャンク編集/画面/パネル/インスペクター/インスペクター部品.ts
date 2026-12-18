import { 造成パネル } from '../造成/造成パネル.ts'
import { 地表ペイントパネル } from '../地表ペイント/地表ペイントパネル.ts'
import { 造成の筆の初期値, 地表の材質の筆の初期値 } from '../../下パネル/筆の初期値.ts'
import { 散布パネル } from '../散布/散布パネル.ts'
import { 地表の焼き直しパネル } from '../地表ペイント/地表の焼き直しパネル.ts'
import { 永続化パネル } from '../永続化/永続化パネル.ts'
import { 等高線パネル } from '../見下ろし図/等高線パネル.ts'
import { 粗マスパネル } from '../見下ろし図/粗マスパネル.ts'
import { 見下ろし図の編集状態 } from '../../見下ろし図/見下ろし図の編集状態.ts'

// チャンクの地形の設定と操作を持つインスペクターの部品。
export class インスペクター部品 {
    private constructor(
        public readonly 地形のブラシ: 造成パネル,
        public readonly 地表の材質: 地表ペイントパネル,
        public readonly 散布: 散布パネル,
        public readonly 地表の焼き直し: 地表の焼き直しパネル,
        public readonly 永続化: 永続化パネル,
        public readonly 等高線: 等高線パネル,
        public readonly 粗マス: 粗マスパネル,
    ) {}

    // 見下ろし図の2パネルの初期値は画面の編集状態と同じ1箇所から取る。表示と実際に使う値がずれないためである。
    public static create(): インスペクター部品 {
        const 初期 = new 見下ろし図の編集状態()
        return new インスペクター部品(
            new 造成パネル(造成の筆の初期値.種別, 造成の筆の初期値.半径メートル, 造成の筆の初期値.強さ),
            new 地表ペイントパネル(地表の材質の筆の初期値.層, 地表の材質の筆の初期値.半径メートル, 地表の材質の筆の初期値.流量),
            new 散布パネル(5.5),
            new 地表の焼き直しパネル(),
            new 永続化パネル(),
            new 等高線パネル(初期.新しい等高線の高さメートル, 初期.等高線を導く間隔メートル),
            new 粗マスパネル(初期.粗マスの一辺の升目数, {
                高さメートル: 初期.粗マスに置く高さメートル,
                高さを置くか: 初期.粗マスに高さを置くか,
                層: 初期.粗マスに置く層,
                層を置くか: 初期.粗マスに層を置くか,
                塗りを消すか: 初期.粗マスの塗りを消すか,
            }),
        )
    }

    public delete(): void {
        this.地形のブラシ.delete()
        this.地表の材質.delete()
        this.散布.delete()
        this.地表の焼き直し.delete()
        this.永続化.delete()
        this.等高線.delete()
        this.粗マス.delete()
    }
}
