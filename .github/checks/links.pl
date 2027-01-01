use strict;
use warnings;
use File::Basename;

chdir dirname(__FILE__) . '/../..' or die "the project: $!";
binmode STDOUT, ':encoding(UTF-8)';

my (%headings, $links, $broken);

sub text {
    my ($file) = @_;
    open(my $from, '<:encoding(UTF-8)', $file) or die "$file: $!";
    local $/;
    my $text = <$from>;
    $text =~ s/^\s*```.*?^\s*```//gms;
    return $text;
}

sub headings {
    my ($file) = @_;
    return $headings{$file} ||= do {
        my %found;
        for my $heading (text($file) =~ /^#+ (.+?)\r?$/gm) {
            my $name = lc $heading;
            $name =~ s/[^\w\- ]//g;
            $name =~ s/ /-/g;
            $found{$name} = 1;
        }
        \%found;
    };
}

for my $page (grep { !m{^target/} } split /\n/, `git ls-files --cached --others --exclude-standard "*.md"`) {
    next unless -e $page;
    my $folder = dirname($page);
    my $text = text($page);
    while ($text =~ /\]\(([^)\s]+)\)|(?:src|srcset)="([^"]+)"/g) {
        my $link = $1 // $2;
        next if $link =~ /^(https?|mailto):/;
        $links++;
        my ($path, $heading) = split /#/, $link, 2;
        my $to = $path eq '' ? $page : $folder eq '.' ? $path : "$folder/$path";
        1 while $to =~ s{[^/]+/\.\./}{};
        my $wrong = !-e $to ? 'leads nowhere' : defined $heading && !headings($to)->{$heading} ? 'has no such heading' : '';
        next unless $wrong;
        $broken++;
        print "$page: $link $wrong\n";
    }
}

print "$links links checked\n";
exit($broken ? 1 : 0);
