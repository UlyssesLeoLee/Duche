//! Paired seeded starting-build comparison. Actual game rules and normal development.
use nemesis_core::ice::{World,Role,Result,MATCH_LIMIT,deck::{Card,Slot}};
const NAMES:[&str;6]=["kinetic","range","magnetic","rescue","harpoon","emp"];const SEEDS:u64=24;
fn loadout(k:usize)->[Card;6]{match k{0=>[Card::Primer,Card::Scatter,Card::Relay,Card::Cannon,Card::Plating,Card::Empty],1=>[Card::Relay,Card::Rail,Card::Relay,Card::Cannon,Card::Plating,Card::Empty],2=>[Card::Primer,Card::Magnet,Card::Cannon,Card::Relay,Card::Plating,Card::Empty],3=>[Card::Primer,Card::Repair,Card::Rescue,Card::Relay,Card::Plating,Card::Empty],4=>[Card::Primer,Card::Harpoon,Card::Scatter,Card::Relay,Card::Plating,Card::Empty],_=>[Card::Primer,Card::Emp,Card::Rocket,Card::Relay,Card::Plating,Card::Empty]}}
fn main(){let mut matrix=[[0u32;6];6];let mut draw_matrix=[[0u32;6];6];let mut usage=[[0u64;7];6];let mut draws=0;let mut cases=0;let mut knocks=0;let mut saves=0;
 for a in 0..6{for b in a+1..6{for seed in 1..=SEEDS{for reverse in [false,true]{
 let blue=if reverse{b}else{a};let red=if reverse{a}else{b};let mut w=World::new(seed,Role::ALL[(seed as usize-1)%Role::ALL.len()]);
 for c in &mut w.cars{let cards=loadout(if c.team==0{blue}else{red});c.deck.slots=cards.map(|card|if card==Card::Empty{Slot::default()}else{Slot{card,rank:1,cd:180}});}
 while w.result.is_none()&&w.tick<MATCH_LIMIT{w.bot_step();}
 match w.result.expect("match limit must settle"){Result::Blue=>{assert_eq!(w.counts()[0],5);matrix[blue][red]+=1;},Result::Red=>{assert_eq!(w.counts()[1],5);matrix[red][blue]+=1;},Result::Draw=>{draws+=1;draw_matrix[blue][red]+=1;}}
 assert!(w.cars.iter().all(|c|c.p.x.is_finite()&&c.p.z.is_finite()));for c in &w.cars{let build=if c.team==0{blue}else{red};usage[build][0]+=c.deck.shots as u64;usage[build][1]+=c.deck.linked as u64;usage[build][2]+=c.deck.supported as u64;usage[build][3]+=c.pushes_out as u64;usage[build][4]+=c.knocks_in as u64;usage[build][5]+=c.assists as u64;usage[build][6]+=c.perfect_drifts as u64;}knocks+=w.knock_ins;saves+=w.push_outs;cases+=1;
 }}}}
 for a in 0..6{for b in a+1..6{println!("ICE_BUILD_PAIR {} {} wins={} losses={} draws={}",NAMES[a],NAMES[b],matrix[a][b],matrix[b][a],draw_matrix[a][b]+draw_matrix[b][a]);}}
 for i in 0..6{println!("ICE_BUILD_USAGE {} shots={} links={} support={} pushes={} knock_ins={} assists={} perfect_drifts={}",NAMES[i],usage[i][0],usage[i][1],usage[i][2],usage[i][3],usage[i][4],usage[i][5],usage[i][6]);}
 println!("ICE_BUILD_CASES={cases} draws={draws} knocks={knocks} saves={saves}");assert_eq!(cases,720);
}
