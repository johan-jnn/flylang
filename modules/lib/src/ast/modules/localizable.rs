use std::ops::Range;

use crate::ast::modules::module::Module;

pub trait BelongsToModule {
    fn module(&self) -> &Module;
    fn module_range(&self) -> &Range<usize>;
    fn original_code(&self) -> String {
        self.module().content[self.module_range().clone()].into()
    }
}

#[derive(Debug, Clone)]
pub struct ModuleLocation {
    module: Box<Module>,
    range: Range<usize>,
}

impl BelongsToModule for ModuleLocation {
    fn module(&self) -> &Module {
        self.module.as_ref()
    }
    fn module_range(&self) -> &Range<usize> {
        &self.range
    }
}

#[derive(Debug, Clone)]
pub struct ModuleLocalized<V> {
    val: V,
    loc: ModuleLocation,
}

impl<V> ModuleLocalized<V> {
    pub fn new(value: V, localisation: ModuleLocation) -> Self {
        Self {
            val: value,
            loc: localisation,
        }
    }
    pub fn create(value: V, module: Box<Module>, range: Range<usize>) -> Self {
        ModuleLocalized::new(value, ModuleLocation { module, range })
    }
}

impl<V> BelongsToModule for ModuleLocalized<V> {
    fn module(&self) -> &Module {
        self.loc.module()
    }

    fn module_range(&self) -> &Range<usize> {
        self.loc.module_range()
    }
}
