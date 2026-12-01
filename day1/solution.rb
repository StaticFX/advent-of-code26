class MyClass
  def solve

    f = File.open('day1/input.txt', 'r')
    solution = f.each_line.tally.max_by(3) { |_line, count| count }.map { |_line, count| _line.to_i }.reduce(1, :*)

    puts solution
  end
end

c = MyClass.new
c.solve
