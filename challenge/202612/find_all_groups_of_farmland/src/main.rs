fn find_firmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    fn f(
        row: usize,
        col: usize,
        land: &mut Vec<Vec<i32>>,
        max_row: &mut usize,
        max_col: &mut usize,
    ) {
        let (rows, cols) = (land.len(), land[0].len());

        land[row][col] = 0;
        *max_row = std::cmp::max(row, *max_row);
        *max_col = std::cmp::max(col, *max_col);

        if row + 1 < rows && land[row + 1][col] == 1 {
            f(row + 1, col, land, max_row, max_col);
        }
        if col + 1 < cols && land[row][col + 1] == 1 {
            f(row, col + 1, land, max_row, max_col);
        }
    }

    let mut land = land;
    let (rows, cols) = (land.len(), land[0].len());
    let mut ret = vec![];
    for i in 0..rows {
        for j in 0..cols {
            if land[i][j] == 1 {
                let mut max_row = i;
                let mut max_col = j;
                f(i, j, &mut land, &mut max_row, &mut max_col);
                ret.push(vec![i as i32, j as i32, max_row as i32, max_col as i32]);
            }
        }
    }

    ret
}

fn main() {
    let land = vec![vec![1, 0, 0], vec![0, 1, 1], vec![0, 1, 1]];
    let ret = find_firmland(land);
    println!("ret={ret:?}");
}

#[test]
fn test() {
    {
        let land = vec![vec![1, 0, 0], vec![0, 1, 1], vec![0, 1, 1]];
        let expected = vec![vec![0, 0, 0, 0], vec![1, 1, 2, 2]];
        let ret = find_firmland(land);
        assert_eq!(ret, expected);
    }
    {
        let land = vec![vec![1, 1], vec![1, 1]];
        let expected = vec![vec![0, 0, 1, 1]];
        let ret = find_firmland(land);
        assert_eq!(ret, expected);
    }
    {
        let land = vec![vec![0]];
        let ret = find_firmland(land);
        assert!(ret.is_empty());
    }
}
