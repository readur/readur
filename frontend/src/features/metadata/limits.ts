/**
 * The API's limits for custom metadata, under their Rust names (src/models/metadata.rs and
 * metadata_filter.rs). A Rust test reads this file and compares every value, so keep each limit a
 * plain number on one line.
 */
export const MAX_METADATA_TEXT_CHARS = 2000;
export const MAX_METADATA_NAME_CHARS = 255;
export const MAX_METADATA_DESCRIPTION_CHARS = 1000;
export const MAX_SELECT_OPTIONS = 100;
export const MAX_OPTION_CHARS = 255;
/** The API refuses a whole request with more conditions, or a longer condition text. */
export const MAX_METADATA_CONDITIONS = 10;
export const MAX_METADATA_CONDITION_CHARS = 255;
