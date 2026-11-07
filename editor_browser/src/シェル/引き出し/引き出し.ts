import { div, LV2HtmlComponentBase, type DivC, type HtmlComponentChild } from 'sengen-ui'
import { 引き出しのパネル } from './引き出しのパネル.ts'
import { 引き出しのクラス, 背景幕のクラス, 開閉の状態 } from './style.css.ts'

// 引き出しとは、狭い画面で、エクスプローラーと開いているファイルの一覧を入れておき、ボタンで左から出す部品のことである。背景を押すと閉じる。
export class 引き出し extends LV2HtmlComponentBase {
    protected _componentRoot: DivC
    private readonly _パネル = new 引き出しのパネル()

    constructor() {
        super()
        this._componentRoot = div({ class: 引き出しのクラス }).childs([div({ class: 背景幕のクラス }).onClick(() => this.閉じる()), this._パネル])
        this.閉じる()
    }

    開く(): void {
        this._componentRoot.setAttribute(開閉の状態.attribute, 開閉の状態.value.開いている)
    }

    閉じる(): void {
        this._componentRoot.setAttribute(開閉の状態.attribute, 開閉の状態.value.閉じている)
    }

    中身を置く(中身List: readonly HtmlComponentChild[]): this {
        this._パネル.中身を置く(中身List)
        return this
    }
}
