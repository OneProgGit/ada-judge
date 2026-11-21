alter table contests
    alter column leaderboard_hidden drop default,
    alter column leaderboard_hidden type hide_mode
        using (
            case
                when leaderboard_hidden THEN 'until_contest_finished'::hide_mode
                else 'not_hidden'::hide_mode
            end
        ),
    alter column leaderboard_hidden set default 'not_hidden',

    alter column solutions_hidden drop default,
    alter column solutions_hidden type hide_mode
        using (
            case
                when solutions_hidden then 'always'::hide_mode
                else 'not_hidden'::hide_mode
            end
        ),
    alter column solutions_hidden set default 'not_hidden';
