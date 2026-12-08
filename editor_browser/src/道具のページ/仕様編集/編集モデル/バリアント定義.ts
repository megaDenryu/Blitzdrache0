import { 組み込みのどれかか } from './カラム型.ts'
import { カラム定義, type カラム差分 } from './カラム定義.ts'
import { 自動IDを埋めた行一覧を作る } from './自動ID採番.ts'

// バリアント定義とは、判別共用体の選択肢1つ分（1つのタグと、その列・行の定義）の不変モデルの
// ことである。更新時は新しいインスタンスを返す。

export class バリアント定義 {
    constructor(
        readonly タグ: string,
        readonly カラム一覧: readonly カラム定義[],
        readonly 行一覧: readonly Record<string, string>[],
    ) {}

    static 作る(
        タグ: string,
        カラム一覧: readonly カラム定義[],
        行一覧: readonly Record<string, string>[],
    ): バリアント定義 {
        return new バリアント定義(タグ, カラム一覧, 行一覧)
    }

    private _差し替える(
        カラム一覧: readonly カラム定義[],
        行一覧: readonly Record<string, string>[],
    ): バリアント定義 {
        return new バリアント定義(this.タグ, カラム一覧, 自動IDを埋めた行一覧を作る(カラム一覧, 行一覧))
    }

    タグを変更する(新タグ: string): バリアント定義 {
        return new バリアント定義(新タグ, this.カラム一覧, this.行一覧)
    }

    カラムを追加する(カラム: カラム定義): バリアント定義 {
        const 更新後行一覧 = this.行一覧.map(行 =>
            組み込みのどれかか(カラム.型, 'autoid') ? { ...行 } : { ...行, [カラム.キー]: '' },
        )
        return this._差し替える([...this.カラム一覧, カラム], 更新後行一覧)
    }

    カラムを削除する(削除位置: number): バリアント定義 {
        const 削除対象 = this.カラム一覧[削除位置]
        if (!削除対象) return this

        const 更新後行一覧 = this.行一覧.map(行 => {
            const 新行 = { ...行 }
            delete 新行[削除対象.キー]
            return 新行
        })
        return new バリアント定義(
            this.タグ,
            this.カラム一覧.filter((_, 位置) => 位置 !== 削除位置),
            更新後行一覧,
        )
    }

    カラムを更新する(更新位置: number, 差分: カラム差分): バリアント定義 {
        const 対象カラム = this.カラム一覧[更新位置]
        if (!対象カラム) return this

        const 更新後カラム = 対象カラム.更新する(差分)
        const 更新後カラム一覧 = this.カラム一覧.map((カラム, 位置) =>
            位置 === 更新位置 ? 更新後カラム : カラム,
        )
        return this._差し替える(更新後カラム一覧, this._行のキーを付け替える(対象カラム.キー, 更新後カラム.キー))
    }

    private _行のキーを付け替える(旧キー: string, 新キー: string): readonly Record<string, string>[] {
        if (旧キー === 新キー) return this.行一覧
        return this.行一覧.map(行 => {
            const 新行 = { ...行 }
            新行[新キー] = 新行[旧キー] ?? ''
            delete 新行[旧キー]
            return 新行
        })
    }

    行を追加する(): バリアント定義 {
        const 新行: Record<string, string> = {}
        for (const カラム of this.カラム一覧) {
            新行[カラム.キー] = ''
        }
        return this._差し替える(this.カラム一覧, [...this.行一覧, 新行])
    }

    行を削除する(削除位置: number): バリアント定義 {
        return this._差し替える(
            this.カラム一覧,
            this.行一覧.filter((_, 位置) => 位置 !== 削除位置),
        )
    }

    セル値を更新する(行位置: number, キー: string, 新値: string): バリアント定義 {
        const 更新後行一覧 = this.行一覧.map((行, 位置) =>
            位置 === 行位置 ? { ...行, [キー]: 新値 } : 行,
        )
        return new バリアント定義(this.タグ, this.カラム一覧, 更新後行一覧)
    }
}
