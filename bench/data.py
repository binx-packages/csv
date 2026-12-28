# Writes the files the benchmark reads: data.py FOLDER
import random, sys
r = random.Random(7)
cities = ["Montreal","Laval","Quebec","Gatineau","Longueuil","Sherbrooke","Saguenay","Lévis","Trois-Rivières","Terrebonne","Saint-Jean-sur-Richelieu","Brossard"]
streets = ["rue Saint-Denis","avenue du Mont-Royal","boulevard Saint-Laurent","rue Sainte-Catherine Ouest","chemin de la Côte-des-Neiges","rue Jarry Est"]
items = ["latte","croissant","bagel, sésame","poutine","tarte au sucre","café \"Le Zinc\"","sirop d'érable","pâté chinois"]
notes = ["","","","leave at the door","call before coming","ring twice, the bell is slow","","for the \"5 à 7\"",""]
def q(s):
    if any(c in s for c in ',"\n\r'): return '"'+s.replace('"','""')+'"'
    return s
folder = sys.argv[1]
with open(folder+"/orders.csv","w") as f:
    f.write("id,placed,city,address,postal_code,item,quantity,price,paid,note\n")
    for i in range(400000):
        row=[str(100000+i),"2026-%02d-%02dT%02d:%02d:00-05:00"%(r.randint(1,12),r.randint(1,28),r.randint(7,20),r.randint(0,59)),r.choice(cities),"%d %s"%(r.randint(1,9999),r.choice(streets)),"H%d%s %d%s%d"%(r.randint(1,9),r.choice("ABCEGHJ"),r.randint(1,9),r.choice("ABCEGHJ"),r.randint(1,9)),r.choice(items),str(r.randint(1,12)),"%.2f"%(r.random()*80),r.choice(["true","false"]),r.choice(notes)]
        f.write(",".join(q(x) for x in row)+"\n")
with open(folder+"/numbers.csv","w") as f:
    f.write("day,bus,stop,latitude,longitude,late,people\n")
    for i in range(1000000):
        f.write("%d,%d,%d,%.5f,%.5f,%d,%d\n"%(r.randint(1,365),r.randint(10,999),r.randint(10000,99999),45.4+r.random()/3,-73.9+r.random()/2,r.randint(-3,40),r.randint(0,90)))
