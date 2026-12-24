$|=1; my $s="lorem ipsum dolor sit amet " x 40; my $h=0;
for (my $i=0;;$i++) { my $t=$s; $t =~ s/(\w+)/ucfirst($1).$i/ge; $h=($h*31+length($t)+ord(substr($t,$i%length($t),1)))%1000000007; print "$i $h\n"; select(undef,undef,undef,0.003); }
