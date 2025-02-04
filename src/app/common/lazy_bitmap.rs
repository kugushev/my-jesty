use alloc::string::String;
use pd::graphics::bitmap;
use pd::graphics::bitmap::Bitmap;

pub struct LazyBitmap {
    path: String,
    bitmap: Option<Bitmap<bitmap::api::Cache>>,
}

impl LazyBitmap {
    pub fn new(path: String) -> Self {
        Self { path, bitmap: None }
    }

    pub fn get(&mut self) -> &Bitmap<bitmap::api::Cache> {
        if self.bitmap.is_none() {
            let bitmap = Bitmap::<bitmap::api::Cache>::load(&self.path).expect(&self.path);
            self.bitmap = Some(bitmap);
        }

        self.bitmap.as_ref().unwrap()
    }
}
