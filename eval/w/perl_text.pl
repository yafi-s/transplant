$|=1; my $s="lorem ipsum dolor sit amet " x 40; my $h=0;
for (my $i=0;;$i++) { my $t=$s; $t =~ s/(\w+)/ucfirst($1).$i/ge; for my $c (unpack "(a7)*", $t) { $h=($h*31+ord($c))%1000000007 } print "$i $h\n"; }
