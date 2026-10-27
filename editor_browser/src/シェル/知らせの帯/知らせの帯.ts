import { DivC, 表示切替 } from 'sengen-ui'
import { 知らせの帯のクラス } from './style.css.ts'

// 知らせの帯とは、操作の結果(基準が古くて断られた・保存した・開けなかったなど)を1つの文で知らせる帯のことである。押すと消える。
export class 知らせの帯 extends DivC {
    constructor() {
        super({ class: 知らせの帯のクラス })
        this.映す(null)
    }

    映す(文: string | null): this {
        this.setTextContent(文 === null ? '' : `${文}(押すと閉じる)`)
        return this.toggleAttribute(表示切替.attribute, 文 === null, 表示切替.value.hidden)
    }
}
