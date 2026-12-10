import { DivC } from 'sengen-ui'
import { 場所が隠れる属性, 区画の場所のクラス } from './style.css.ts'

// 区画の場所とは、1つ以上の区画の部品を入れ、表示の切り替えで出し入れする枠のことである。
// 広い画面と狭い画面の配置が、どの枠をどこへ置くかを決める。枠の中身は、部品群が入れる。
export class 区画の場所 extends DivC {
    constructor() {
        super({ class: 区画の場所のクラス })
    }

    表示するかを決める(表示する: boolean): this {
        return this.toggleAttribute(場所が隠れる属性.attribute, !表示する, 場所が隠れる属性.value.隠れる)
    }
}
