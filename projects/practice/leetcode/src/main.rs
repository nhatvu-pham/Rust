// impl Solution {
    pub fn min_falling_path_sum(matrix: Vec<Vec<i32>>) -> i32 {
        let n = matrix.len();
        let mut min_fall_path = vec![vec![0; n]; n];
        for i in 0..n {
            min_fall_path[0][i] = matrix[0][i];
        }
        
        for i in 1..n {
            for j in 0..n {
                min_fall_path[i][j] = min_fall_path[i - 1][j];
                
                if j > 0 && min_fall_path[i][j] > min_fall_path[i - 1][j - 1] {
                    min_fall_path[i][j] = min_fall_path[i - 1][j - 1];
                }

                if j < n - 1 && min_fall_path[i][j] > min_fall_path[i - 1][j + 1] {
                    min_fall_path[i][j] = min_fall_path[i - 1][j + 1];
                }

                min_fall_path[i][j] += matrix[i][j];
            }
        }

        *min_fall_path[n - 1].iter().min().unwrap()
    }
// }

fn main() {
    println!("{}", min_falling_path_sum(vec![vec![2, 1, 3], vec![6, 5, 4], vec![7, 8, 9]]));
}
