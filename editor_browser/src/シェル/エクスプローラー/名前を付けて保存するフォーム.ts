import { div, LV2HtmlComponentBase, textInput, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { 拡張子の表記, プロジェクトフォルダーからの相対パスの表記 } from '../../生成/Webの契約.ts'
import { 場所の下の位置の表記 } from '../モデル/プロジェクトの木/位置の表記.ts'
import { 入力欄のクラス, 押せるボタン } from '../道具のページの契約/index.ts'
import { フォームのクラス, 小見出しのクラス } from './style.css.ts'
import { 保存先の表記 } from './保存先の表記.ts'
import { 場所の表示 } from './場所の表示.ts'

export interface I名前を付けて保存するフォーム配線 {
    on保存する(保存先: プロジェクトフォルダーからの相対パスの表記): void
}

// 名前を付けて保存するフォームとは、選んでいるファイルの新しい保存先の名前を打って、木で選んでいる場所の下へ、その名前で保存する入力のことである。拡張子は、選んでいるファイルの道具の拡張子になる。名前に斜線を含めると、場所の下のフォルダーへ保存する。
// 名前の打ちかけは、画面の幅の区分が変わっても、押した後も残る(新しく作るフォームと同じ)。選んでいるファイルが無いときと、拡張子が分からないときは、押せない。
export class 名前を付けて保存するフォーム extends LV2HtmlComponentBase implements I配線可能<I名前を付けて保存するフォーム配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I名前を付けて保存するフォーム配線>('名前を付けて保存するフォーム')
    private readonly _保存 = new 押せるボタン('名前を付けて保存')
    private readonly _場所 = new 場所の表示()
    private 拡張子の今: 拡張子の表記 | null = null
    private 場所の今: プロジェクトフォルダーからの相対パスの表記 | null = null

    constructor() {
        super()
        const 名前の入力 = textInput({ placeholder: '新しい名前', class: 入力欄のクラス })
        this._componentRoot = (
            div({ class: フォームのクラス }).childs([
                div({ class: 小見出しのクラス, text: '名前を付けて保存' }),
                this._場所,
                名前の入力,
                this._保存.onClick(() => this.保存する(名前の入力.getValue().trim()))])
        )
        this.対象を置く(null, false)
    }

    配線する(配線: I名前を付けて保存するフォーム配線): this {
        this._配線.配線する(配線)
        return this
    }

    // 選んでいるファイルの道具の拡張子(分からなければ null)と、操作できるか(ファイルを選んでいて、つながっている)を置く。
    対象を置く(拡張子: 拡張子の表記 | null, 操作できるか: boolean): void {
        this.拡張子の今 = 拡張子
        this._保存.使えるかを設定する(操作できるか && 拡張子 !== null)
    }

    場所を置く(場所: プロジェクトフォルダーからの相対パスの表記 | null): void {
        this.場所の今 = 場所
        this._場所.場所を置く(場所)
    }

    private 保存する(名前: string): void {
        if (名前 === '' || this.拡張子の今 === null) return
        this._配線.先.on保存する(保存先の表記(場所の下の位置の表記(this.場所の今, 名前), this.拡張子の今))
    }
}
