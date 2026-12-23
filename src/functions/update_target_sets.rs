use crate::PackageId;
use cargo_lock::Package;
use core::iter::successors;
use std::collections::{BTreeMap, BTreeSet};

pub fn update_target_sets(packages: &[Package], yanked: PackageId) -> impl Iterator<Item = BTreeSet<PackageId>> {
    let dependents = packages
        .iter()
        .filter(|package| package.source.is_some())
        .flat_map(|package| {
            package
                .dependencies
                .iter()
                .map(move |dependency| (PackageId::from(dependency), PackageId::from(package)))
        })
        .fold(BTreeMap::<_, BTreeSet<_>>::new(), |mut dependents, (dependency, package)| {
            dependents.entry(dependency).or_default().insert(package);
            dependents
        });
    successors(Some(BTreeSet::from([yanked])), move |targets| {
        let next = targets
            .iter()
            .filter_map(|id| dependents.get(id))
            .flatten()
            .chain(targets)
            .cloned()
            .collect::<BTreeSet<_>>();
        (next.len() > targets.len()).then_some(next)
    })
}
