import { div, DivC, 表示切替 } from 'sengen-ui'
import { 知らせの帯のクラス } from './style.css.ts'

// 知らせの帯とは、操作の結果(基準が古くて断られた・保存した・開けなかったなど)を並べる帯のことである。押すと全部消える。
export class 知らせの帯 extends DivC {
    constructor() {
        super({ class: 知らせの帯のクラス })
        this.映す([])
    }

    映す(文List: readonly string[]): this {
        this.clearChildren().childs(文List.map((文) => div({ text: 文 })))
        if (文List.length > 0) this.child(div({ text: '押すとすべて閉じる' }))
        return this.toggleAttribute(表示切替.attribute, 文List.length === 0, 表示切替.value.hidden)
    }
}
