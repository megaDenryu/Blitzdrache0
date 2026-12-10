import type { 木の位置 } from './木の位置.ts'

// 位置Mapとは、木の位置を鍵にして値を探す表のことである。位置の契約の表記を鍵の文字列にする所を、ここ1か所に閉じる。
export class 位置Map<T> {
    private readonly 表 = new Map<string, T>()

    置く(位置: 木の位置, 値: T): void {
        this.表.set(位置.to契約の表記(), 値)
    }

    探す(位置: 木の位置): T | undefined {
        return this.表.get(位置.to契約の表記())
    }

    値List(): readonly T[] {
        return [...this.表.values()]
    }
}
