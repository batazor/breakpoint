//! Загрузка баланс-таблицы из внешнего RON-файла.

use std::{fs, path::Path};

use game_types::GameBalance;

const GAME_BALANCE_PATH: &str = "assets/game_balance.ron";

pub fn load_game_balance() -> GameBalance {
    let path = Path::new(GAME_BALANCE_PATH);
    let Ok(text) = fs::read_to_string(path) else {
        eprintln!(
            "balance: failed to read {}, falling back to defaults",
            path.display()
        );
        return GameBalance::default();
    };

    match ron::from_str::<GameBalance>(&text) {
        Ok(balance) => balance,
        Err(err) => {
            eprintln!(
                "balance: failed to parse {}: {err}, falling back to defaults",
                path.display()
            );
            GameBalance::default()
        }
    }
}
