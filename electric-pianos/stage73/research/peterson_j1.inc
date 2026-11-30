* Rhodes 80 W Suitcase, figure 11-8, continuation of peterson_audio.cir.
* gl/gr encode the instantaneous ORP61 conductances in siemens.
* rint is the resistance from the strapped R1A wiper to ground.
.subckt peterson_j1 optical supply pin2 pin3 gl gr params: rint=12500
Borp1 optical tap1 I={v(optical,tap1)*v(gl)}
Borp2 optical tap2 I={v(optical,tap2)*v(gr)}
Rfeed optical mix 10k
Rarm1 mix tap1 47k
Rarm2 mix tap2 47k
Rint mix 0 {max(.01,rint)}

Rrail supply rail 4.7k
Crail rail 0 100u
Rtop rail bias 47k
Rbottom bias 0 47k
Cbias bias 0 10u
Cin1 tap1 base1 .22u
Rbase1 bias base1 100k
Qout1 rail base1 e1 QN
Re1 e1 0 4.7k
Cout1 e1 pin2 5u
Cin2 tap2 base2 .22u
Rbase2 bias base2 100k
Qout2 rail base2 e2 QN
Re2 e2 0 4.7k
Cout2 e2 pin3 5u
.ends peterson_j1
