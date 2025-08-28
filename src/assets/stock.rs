
pub struct Stock {
    ticker: String,
    share_price: f32
}

impl Stock {
    pub fn new(ticker: String, share_price: f32) -> Stock {
        Stock {
            ticker,
            share_price
        }
    }
    pub fn setPrice(&mut self, new_share_price: f32) {
        self.share_price = new_share_price;
    }
}