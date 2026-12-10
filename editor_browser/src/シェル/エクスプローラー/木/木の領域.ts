import { div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { 行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import type { 木の表示 } from '../../モデル/プロジェクトの木/木の表示.ts'
import { 案内のクラス } from '../style.css.ts'
import { ファイルの行 } from './ファイルの行.ts'
import { フォルダーの行 } from './フォルダーの行.ts'
import { 領域のクラス } from './style.css.ts'

export interface I木の領域配線 {
    on押した(行: 行の内容): void
}

// 木の領域とは、エクスプローラーのうち、プロジェクトの実ファイルの木(フォルダーとファイルの行の並び)を出す所のことである。取得中・取得に失敗したときと、ファイルが無いときは、案内の文を出す。
// 前に映した内容と同じなら作り直さない。取り直しで中身が変わっていないとき、押している途中の行を壊さないためである。
export class 木の領域 extends LV2HtmlComponentBase implements I配線可能<I木の領域配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I木の領域配線>('木の領域')
    private 前の署名 = ''

    constructor() {
        super()
        this._componentRoot = div({ class: 領域のクラス })
    }

    配線する(配線: I木の領域配線): this {
        this._配線.配線する(配線)
        return this
    }

    映す(表示: 木の表示): void {
        const 署名 = JSON.stringify(表示)
        if (署名 === this.前の署名) return
        this.前の署名 = 署名
        switch (表示.種類) {
            case '案内だけ':
                this._componentRoot.clearChildren().child(div({ class: 案内のクラス, text: 表示.文 }))
                break
            case '木':
                this._componentRoot.clearChildren().childs([
                    表示.案内 === null ? undefined : div({ class: 案内のクラス, text: 表示.案内 }),
                    ...行の部品群(表示.行List, (行) => this._配線.先.on押した(行)),
                    表示.読めずに飛ばした項目の数 > 0 ? div({ class: 案内のクラス, text: `読めずに飛ばした項目が ${表示.読めずに飛ばした項目の数} 件ある` }) : undefined])
                break
        }
    }
}

function* 行の部品群(行List: readonly 行の内容[], 押した: (行: 行の内容) => void): Iterable<フォルダーの行 | ファイルの行> {
    for (const 行 of 行List) {
        yield 行.行の種類 === 'フォルダー'
            ? new フォルダーの行(行).配線する({ on押した: () => 押した(行) })
            : new ファイルの行(行).配線する({ on押した: () => 押した(行) })
    }
}
