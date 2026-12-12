import { DivC, SelectC, SpanC, TextInputC, div } from 'sengen-ui'
import type { 仕様バリアント素データ } from '../../../生成/仕様編集.ts'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import { 集計のクラス, 表の操作欄のクラス } from './style.css.ts'
import { 値ごとの行数, 表示する行 } from './表示する行.ts'

const ページの行数 = 100

// バリアントごとの表示条件とページを持つ。条件は文書の更新や保存に含めない。
export class 行の表示と集計の欄 extends DivC {
    private readonly 絞る列 = new SelectC().setAttribute('aria-label', '絞り込む列')
    private readonly 絞る値 = new TextInputC({ placeholder: '完全一致する値' }).setAttribute('aria-label', '完全一致する値')
    private readonly 並べる列 = new SelectC().setAttribute('aria-label', '並べ替える列')
    private readonly 順序 = new SelectC({ options: [{ value: '昇順', text: '昇順' }, { value: '降順', text: '降順' }] }).setAttribute('aria-label', '並べ替えの順序')
    private readonly 集計列 = new SelectC().setAttribute('aria-label', '値ごとに集計する列')
    private readonly 前 = new 押せるボタン('前の100行')
    private readonly 次 = new 押せるボタン('次の100行')
    private readonly 末尾 = new 押せるボタン('最後のページ')
    private readonly 件数 = new SpanC().setAttribute('aria-live', 'polite')
    private readonly 集計 = new DivC({ class: 集計のクラス })
    private ページ = 0
    private 最後のページ = 0
    private 列の並び = ''
    private 位置: バリアントの位置 | undefined

    constructor(映し直す: () => void) {
        super()
        const 条件を変える = () => {
            this.ページ = 0
            映し直す()
        }
        for (const 欄 of [this.絞る列, this.並べる列, this.順序]) 欄.onSelectChange(条件を変える)
        this.絞る値.onChange(条件を変える)
        this.集計列.onSelectChange(映し直す)
        this.前.onClick(() => {
            this.ページ--
            映し直す()
        })
        this.次.onClick(() => {
            this.ページ++
            映し直す()
        })
        this.末尾.onClick(() => {
            this.ページ = this.最後のページ
            映し直す()
        })
        this.childs([
            div({ class: 表の操作欄のクラス }).childs([this.絞る列, this.絞る値, this.並べる列, this.順序, this.集計列]),
            div({ class: 表の操作欄のクラス }).childs([this.件数, this.前, this.次, this.末尾]),
            this.集計,
        ])
    }

    映す(位置: バリアントの位置, バリアント: 仕様バリアント素データ): number[] {
        this.列を合わせる(バリアント)
        if (位置.シート識別子 !== this.位置?.シート識別子 || 位置.バリアント位置 !== this.位置?.バリアント位置) {
            this.位置 = 位置
            this.絞る列.setValue('')
            this.絞る値.setValue('')
            this.並べる列.setValue('')
            this.順序.setValue('昇順')
            this.集計列.setValue('')
            this.ページ = 0
        }
        const 絞る列 = this.絞る列.getValue()
        const 並べる列 = this.並べる列.getValue()
        this.絞る値.setDisabled(絞る列 === '')
        this.順序.setDisabled(並べる列 === '')
        const 行位置 = 表示する行(バリアント, 絞る列 ? 絞る列.slice(1) : undefined, this.絞る値.getValue(), 並べる列 ? 並べる列.slice(1) : undefined, this.順序.getValue() === '降順')
        this.最後のページ = Math.max(0, Math.ceil(行位置.length / ページの行数) - 1)
        this.ページ = Math.max(0, Math.min(this.ページ, this.最後のページ))
        const 開始 = this.ページ * ページの行数
        const 終わり = Math.min(開始 + ページの行数, 行位置.length)
        const 範囲 = 行位置.length === 0 ? '0行' : `${開始 + 1}〜${終わり}行`
        this.件数.setTextContent(`${範囲}を表示 ／ 一致 ${行位置.length}行 ／ 全 ${バリアント.rows.length}行`)
        this.前.使えるかを設定する(this.ページ > 0)
        this.次.使えるかを設定する(this.ページ < this.最後のページ)
        this.末尾.使えるかを設定する(this.ページ < this.最後のページ)
        const 集計列 = this.集計列.getValue()
        const 集計 = 集計列 ? 値ごとの行数(バリアント, 行位置, 集計列.slice(1)) : []
        this.集計.setTextContent(集計.map(([値, 数]) => `${値 === undefined ? '未入力' : JSON.stringify(値)} ${数}行`).join(' ／ '))
        return 行位置.slice(開始, 終わり)
    }

    private 列を合わせる(バリアント: 仕様バリアント素データ): void {
        const 並び = JSON.stringify(バリアント.columns.map((列) => 列.key))
        if (並び === this.列の並び) return
        this.列の並び = 並び
        const 欄の列 = [[this.絞る列, '絞り込みなし', '絞り込み'], [this.並べる列, '保存順', '並べ替え'], [this.集計列, '値ごとの集計なし', '集計']] as const
        for (const [欄, 既定, 操作] of 欄の列) {
            const 選択肢 = バリアント.columns.map((列) => ({ value: `:${列.key}`, text: `${操作}（${列.key || '空の列名'}）` }))
            const 値 = 欄.getValue()
            欄.setOptions([{ value: '', text: 既定 }, ...選択肢])
            欄.setValue(選択肢.some((項目) => 項目.value === 値) ? 値 : '')
        }
        this.ページ = 0
    }
}
