import { DivC, type HtmlComponentChild } from 'sengen-ui'
import { パネルのクラス } from './style.css.ts'

// 引き出しのパネルとは、引き出しの中で左から出てくる、中身を入れる板のことである。
export class 引き出しのパネル extends DivC {
    constructor() {
        super({ class: パネルのクラス })
    }

    中身を置く(中身List: readonly HtmlComponentChild[]): this {
        return this.clearChildren().childs(中身List)
    }
}
