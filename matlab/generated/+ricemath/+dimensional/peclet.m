function out = peclet(varargin)
% PECLET Call the C peclet function.
% Usage: out = ricemath.dimensional.peclet(v, l, alpha)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('peclet', varargin{:});
end
