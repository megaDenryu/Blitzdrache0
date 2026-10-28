// 文書タブの表示とは、文書タブを画面へ映すための、変わらない写しのことである。
export interface 文書タブの表示 {
    readonly 番号: number
    readonly 名前: string
    readonly 保存済みか: boolean
    readonly 選ばれているか: boolean
}

export function 表示の名前(表示: 文書タブの表示): string {
    return 表示.保存済みか ? 表示.名前 : `${表示.名前}(未保存)`
}
