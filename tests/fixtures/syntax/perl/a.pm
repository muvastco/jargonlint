#!/usr/bin/perl
# zork comment here
package Zork::Thing;
use strict;

=head1 NAME

Zork thing for the docs.

=cut

my $zork_count = 3;
my @zork_list = qw(zork alpha);
my %zork_map = (key => "zork value $zork_count");
my $plain = 'zork single';
my $text = <<"END";
Some zork text in a heredoc.
END
if ($zork_count =~ /match/) {
    print "zork found\n";
}
sub zork_run {
    my ($self) = @_;
    return $#zork_list;
}
1;
__END__
zork data after end
