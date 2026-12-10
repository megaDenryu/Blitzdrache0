import { div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { 行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import type { 木の表示 } from '../../モデル/プロジェクトの木/木の表示.ts'
import { 案内の欄 } from '../案内の欄.ts'
import { 行の入れ物 } from './行の入れ物.ts'
import { 領域のクラス } from './style.css.ts'

export interface I木の領域配線 {
    on押した(行: 行の内容): void
}

// 木の領域とは、エクスプローラーのうち、プロジェクトの実ファイルの木(フォルダーとファイルの行)を出す所のことである。画面の高さの残りを埋め、増えうる行だけをこの中でスクロールさせる。
// 取得中・取得に失敗したときと、ファイルが無いときは、案内の文を出す。行は行の入れ物が、変わった行だけを更新して映す。
export class 木の領域 extends LV2HtmlComponentBase implements I配線可能<I木の領域配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I木の領域配線>('木の領域')
    private readonly _案内 = new 案内の欄()
    private readonly _行の入れ物 = new 行の入れ物()
    private readonly _飛ばした項目 = new 案内の欄()

    constructor() {
        super()
        this._componentRoot = this._ルートを構築する()
    }

    配線する(配線: I木の領域配線): this {
        this._配線.配線する(配線)
        return this
    }

    映す(表示: 木の表示): void {
        switch (表示.種類) {
            case '案内だけ':
                this._案内.文を置く(表示.文)
                this._行の入れ物.映す([])
                this._飛ばした項目.文を置く(null)
                return
            case '木':
                this._案内.文を置く(表示.案内)
                this._行の入れ物.映す(表示.行List)
                this._飛ばした項目.文を置く(表示.読めずに飛ばした項目の数 > 0 ? `読めずに飛ばした項目が ${表示.読めずに飛ばした項目の数} 件ある` : null)
                return
        }
    }

    private _ルートを構築する(): DivC {
        return (
            div({ class: 領域のクラス }).childs([
                this._案内,
                this._行の入れ物.配線する({ on押した: (行) => this._配線.先.on押した(行) }),
                this._飛ばした項目])
        )
    }
}
