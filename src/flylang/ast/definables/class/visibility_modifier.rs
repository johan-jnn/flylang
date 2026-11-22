pub enum ClassItemVisibility {
    Public(),
    Protected(),
    Private(),
}

pub struct Visibility<V> {
    pub visibility: ClassItemVisibility,
    pub element: V,
}
