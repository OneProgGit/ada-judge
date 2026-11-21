create type hide_mode as enum (
    'not_hidden',
    'until_contest_finished',
    'always'
);
alter table problems_subgroups rename column depends_on to required;
