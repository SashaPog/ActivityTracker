//! Row ids, one type per table.

macro_rules! id_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub i64);
    };
}

id_type!(
    /// Row id in `apps`.
    AppId
);
id_type!(
    /// Row id in `titles`.
    TitleId
);
id_type!(
    /// Row id in `urls`.
    UrlId
);
id_type!(
    /// Row id in `sites`.
    SiteId
);
id_type!(
    /// Row id in `aliases`.
    AliasId
);
id_type!(
    /// Row id in `kept_names`.
    KeptId
);
id_type!(
    /// Row id in `categories`.
    CategoryId
);
id_type!(
    /// Row id in `segments`.
    SegmentId
);
id_type!(
    /// Row id in `privacy_rules`.
    RuleId
);
